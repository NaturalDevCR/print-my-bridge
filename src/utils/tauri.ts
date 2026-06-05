/**
 * Tauri environment detection utilities
 */

// Extend Window interface to include Tauri properties
declare global {
  interface Window {
    __TAURI__?: {
      core?: any;
      app?: {
        getVersion?: () => Promise<string>;
      };
    };
  }
}

/**
 * Check if the application is running in Tauri environment
 * Uses runtime detection to avoid module loading issues
 */
export const isTauri = (() => {
  if (typeof window === 'undefined') {
    return false;
  }
  
  // Check for various Tauri indicators
  const hasTauriInternals = '__TAURI_INTERNALS__' in window;
  const hasTauriGlobal = '__TAURI__' in window;
  const hasTauriMetadata = '__TAURI_METADATA__' in window;
  const isTauriApp = window.location.protocol === 'tauri:';
  
  console.log('DEBUG Tauri Detection:', {
    hasTauriInternals,
    hasTauriGlobal,
    hasTauriMetadata,
    isTauriApp,
    protocol: window.location.protocol,
    userAgent: navigator.userAgent.includes('Tauri')
  });
  
  return hasTauriInternals || hasTauriGlobal || hasTauriMetadata || isTauriApp;
})();

/**
 * Runtime check for Tauri environment (function version for dynamic checking)
 */
export const checkIsTauri = (): boolean => {
  if (typeof window === 'undefined') {
    return false;
  }
  
  return '__TAURI_INTERNALS__' in window || 
         '__TAURI__' in window || 
         '__TAURI_METADATA__' in window || 
         window.location.protocol === 'tauri:' ||
         navigator.userAgent.includes('Tauri');
};

/**
 * Check if Tauri API is available
 */
export const isTauriApiAvailable = () => {
  try {
    return typeof window !== 'undefined' && 
           window.__TAURI__ && 
           typeof window.__TAURI__.core !== 'undefined';
  } catch {
    return false;
  }
};

/**
 * Get Tauri version if available
 */
export const getTauriVersion = () => {
  try {
    return isTauri ? window.__TAURI__?.app?.getVersion?.() : null;
  } catch {
    return null;
  }
};