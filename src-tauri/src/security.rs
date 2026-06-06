use axum::{
    body::Body,
    extract::{ConnectInfo, Request},
    http::{header::HeaderName, HeaderValue, StatusCode},
    middleware::Next,
    response::Response,
};
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use std::{
    collections::{HashMap, VecDeque},
    net::{IpAddr, SocketAddr},
    time::{Duration, Instant},
};

pub const MAX_BODY_BYTES: usize = 25 * 1024 * 1024;

static RATE_LIMITER: Lazy<RequestRateLimiter> =
    Lazy::new(|| RequestRateLimiter::new(30, Duration::from_secs(1)));

pub struct RequestRateLimiter {
    burst: usize,
    window: Duration,
    requests: Mutex<HashMap<IpAddr, VecDeque<Instant>>>,
}

impl RequestRateLimiter {
    pub fn new(burst: usize, window: Duration) -> Self {
        Self {
            burst,
            window,
            requests: Mutex::new(HashMap::new()),
        }
    }

    pub fn allow(&self, ip: IpAddr, now: Instant) -> bool {
        let mut requests = self.requests.lock();
        let hits = requests.entry(ip).or_default();
        while hits
            .front()
            .map(|seen_at| now.duration_since(*seen_at) >= self.window)
            .unwrap_or(false)
        {
            hits.pop_front();
        }

        if hits.len() >= self.burst {
            return false;
        }

        hits.push_back(now);
        true
    }
}

pub async fn rate_limit_middleware(
    request: Request<Body>,
    next: Next,
) -> Result<Response, StatusCode> {
    let ip = request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|ConnectInfo(addr)| addr.ip())
        .unwrap_or(IpAddr::from([127, 0, 0, 1]));

    if !RATE_LIMITER.allow(ip, Instant::now()) {
        return Err(StatusCode::TOO_MANY_REQUESTS);
    }

    Ok(next.run(request).await)
}

pub async fn security_headers_middleware(request: Request<Body>, next: Next) -> Response {
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    headers.insert("x-content-type-options", HeaderValue::from_static("nosniff"));
    headers.insert("x-frame-options", HeaderValue::from_static("DENY"));
    headers.insert(
        HeaderName::from_static("referrer-policy"),
        HeaderValue::from_static("no-referrer"),
    );
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        net::IpAddr,
        time::{Duration, Instant},
    };

    #[test]
    fn rate_limiter_blocks_after_burst_and_recovers_after_window() {
        let limiter = RequestRateLimiter::new(2, Duration::from_secs(1));
        let ip: IpAddr = "127.0.0.1".parse().unwrap();
        let now = Instant::now();

        assert!(limiter.allow(ip, now));
        assert!(limiter.allow(ip, now));
        assert!(!limiter.allow(ip, now));
        assert!(limiter.allow(ip, now + Duration::from_secs(2)));
    }
}
