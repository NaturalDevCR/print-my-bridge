import { computed, ref } from "vue";

export type ThemePreference = "light" | "dark" | "system";
export type ResolvedTheme = "light" | "dark";

export const THEME_STORAGE_KEY = "print-my-bridge:ui-theme";

const themePreference = ref<ThemePreference>(readStoredTheme());

function readStoredTheme(): ThemePreference {
  if (typeof window === "undefined") return "system";
  const stored = window.localStorage.getItem(THEME_STORAGE_KEY);
  return stored === "light" || stored === "dark" || stored === "system" ? stored : "system";
}

function prefersDark(): boolean {
  return typeof window !== "undefined"
    && window.matchMedia?.("(prefers-color-scheme: dark)").matches === true;
}

function ensureColorSchemeMeta(): HTMLMetaElement | null {
  if (typeof document === "undefined") return null;
  let meta = document.querySelector<HTMLMetaElement>('meta[name="color-scheme"]');
  if (!meta) {
    meta = document.createElement("meta");
    meta.name = "color-scheme";
    document.head.append(meta);
  }
  return meta;
}

export function resolveTheme(preference: ThemePreference = themePreference.value): ResolvedTheme {
  if (preference === "system") return prefersDark() ? "dark" : "light";
  return preference;
}

export function applyThemePreference(preference: ThemePreference = themePreference.value): void {
  const resolved = resolveTheme(preference);
  document.documentElement.classList.toggle("dark", resolved === "dark");
  document.documentElement.dataset.theme = preference;

  const meta = ensureColorSchemeMeta();
  if (meta) meta.content = preference === "system" ? "light dark" : preference;
}

export function setThemePreference(preference: ThemePreference): void {
  themePreference.value = preference;
  window.localStorage.setItem(THEME_STORAGE_KEY, preference);
  applyThemePreference(preference);
}

export function initializeTheme(): void {
  themePreference.value = readStoredTheme();
  applyThemePreference(themePreference.value);

  window
    .matchMedia?.("(prefers-color-scheme: dark)")
    .addEventListener("change", () => {
      if (themePreference.value === "system") applyThemePreference("system");
    });
}

export function useTheme() {
  const resolvedTheme = computed(() => resolveTheme(themePreference.value));
  return {
    themePreference,
    resolvedTheme,
    setThemePreference,
  };
}
