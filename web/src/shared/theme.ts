export type Theme = 'dark' | 'light' | 'high-contrast';

export const THEME_STORAGE_KEY = 'omnim.theme';

/** Resolve the initial theme from an explicit choice, else the OS preference. */
export function resolveInitialTheme(
  stored: string | null,
  prefersLight: boolean,
  prefersContrastMore = false,
): Theme {
  if (stored === 'dark' || stored === 'light' || stored === 'high-contrast') return stored;
  // A11Y §8: `prefers-contrast: more` auto-applies the high-contrast theme on
  // first launch; an explicit choice always wins.
  if (prefersContrastMore) return 'high-contrast';
  return prefersLight ? 'light' : 'dark';
}

export function loadTheme(): Theme {
  if (typeof window === 'undefined') return 'dark';
  const prefersLight = window.matchMedia?.('(prefers-color-scheme: light)').matches ?? false;
  const prefersContrastMore = window.matchMedia?.('(prefers-contrast: more)').matches ?? false;
  return resolveInitialTheme(
    window.localStorage.getItem(THEME_STORAGE_KEY),
    prefersLight,
    prefersContrastMore,
  );
}

/** A11Y §8: the theme button cycles dark → light → high contrast → dark. */
export function nextTheme(theme: Theme): Theme {
  if (theme === 'dark') return 'light';
  if (theme === 'light') return 'high-contrast';
  return 'dark';
}

export function saveTheme(theme: Theme): void {
  if (typeof window === 'undefined') return;
  window.localStorage.setItem(THEME_STORAGE_KEY, theme);
}

/** The single DOM write for theming: components read CSS custom properties. */
/** DESIGN_SYSTEM §3.4: the high-contrast mapping is pinned to `data-theme="hc"`
 *  (the persisted choice keeps the readable `high-contrast` value). */
export function themeAttribute(theme: Theme): string {
  return theme === 'high-contrast' ? 'hc' : theme;
}

export function applyTheme(theme: Theme, root: HTMLElement | null = null): void {
  const el = root ?? (typeof document === 'undefined' ? null : document.documentElement);
  if (!el) return;
  el.dataset.theme = themeAttribute(theme);
}
