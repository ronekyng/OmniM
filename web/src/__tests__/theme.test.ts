import { describe, expect, it } from 'vitest';
import { nextTheme, resolveInitialTheme } from '../shared/theme';

describe('theme resolution (UI-DS-02)', () => {
  it('uses an explicit stored choice', () => {
    expect(resolveInitialTheme('light', false)).toBe('light');
    expect(resolveInitialTheme('dark', true)).toBe('dark');
    expect(resolveInitialTheme('high-contrast', false)).toBe('high-contrast');
  });

  it('falls back to the OS preference', () => {
    expect(resolveInitialTheme(null, true)).toBe('light');
    expect(resolveInitialTheme(null, false)).toBe('dark');
    expect(resolveInitialTheme('auto', true)).toBe('light');
  });

  it('auto-applies high contrast when prefers-contrast: more (A11Y §8)', () => {
    expect(resolveInitialTheme(null, false, true)).toBe('high-contrast');
    expect(resolveInitialTheme(null, true, true)).toBe('high-contrast');
    // An explicit choice always wins over the media preference.
    expect(resolveInitialTheme('light', false, true)).toBe('light');
    expect(resolveInitialTheme('dark', true, true)).toBe('dark');
  });

  it('cycles dark → light → high contrast → dark', () => {
    expect(nextTheme('dark')).toBe('light');
    expect(nextTheme('light')).toBe('high-contrast');
    expect(nextTheme('high-contrast')).toBe('dark');
  });
});
