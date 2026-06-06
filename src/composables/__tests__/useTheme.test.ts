import { beforeEach, describe, expect, it, vi } from "vitest";

describe("useTheme", () => {
  beforeEach(() => {
    vi.resetModules();
    localStorage.clear();
    document.documentElement.className = "";
    document.head.innerHTML = '<meta name="color-scheme" content="light dark">';
    Object.defineProperty(window, "matchMedia", {
      writable: true,
      value: vi.fn().mockImplementation((query: string) => ({
        matches: query.includes("dark"),
        media: query,
        addEventListener: vi.fn(),
        removeEventListener: vi.fn(),
      })),
    });
  });

  it("applies dark preference and persists only UI theme", async () => {
    const { setThemePreference, THEME_STORAGE_KEY } = await import("../useTheme");

    setThemePreference("dark");

    expect(document.documentElement.classList.contains("dark")).toBe(true);
    expect(document.querySelector<HTMLMetaElement>('meta[name="color-scheme"]')?.content).toBe("dark");
    expect(localStorage.getItem(THEME_STORAGE_KEY)).toBe("dark");
  });

  it("uses system preference without pinning color-scheme meta", async () => {
    const { setThemePreference, resolveTheme } = await import("../useTheme");

    setThemePreference("system");

    expect(resolveTheme("system")).toBe("dark");
    expect(document.documentElement.classList.contains("dark")).toBe(true);
    expect(document.querySelector<HTMLMetaElement>('meta[name="color-scheme"]')?.content).toBe("light dark");
  });
});
