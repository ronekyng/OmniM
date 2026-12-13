import { expect, test } from '@playwright/test';

/** A11Y §8 / UI-A11Y-07: the high-contrast theme is audited against the
 *  contract — black surfaces, white text, ≥4.5:1 text contrast, ≥3:1 borders,
 *  a 2 px white focus ring with an inner black ring, ≥1.5 px icon strokes and
 *  no shadows. It also auto-applies under `prefers-contrast: more` when no
 *  explicit choice exists. */

type Rgba = { r: number; g: number; b: number; a: number };

function parseColor(value: string): Rgba {
  const fn = value.match(/rgba?\(([^)]+)\)/);
  if (fn) {
    const parts = fn[1].split(',').map((p) => parseFloat(p.trim()));
    return { r: parts[0], g: parts[1], b: parts[2], a: parts.length > 3 ? parts[3] : 1 };
  }
  const hex = value.match(/^#([0-9a-f]{3}|[0-9a-f]{6})$/i);
  if (hex) {
    const h = hex[1];
    const full = h.length === 3 ? h.split('').map((c) => c + c).join('') : h;
    return {
      r: parseInt(full.slice(0, 2), 16),
      g: parseInt(full.slice(2, 4), 16),
      b: parseInt(full.slice(4, 6), 16),
      a: 1,
    };
  }
  throw new Error(`unparsed colour: ${value}`);
}

function channel(c: number): number {
  const s = c / 255;
  return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
}

function luminance(c: Rgba): number {
  return 0.2126 * channel(c.r) + 0.7152 * channel(c.g) + 0.0722 * channel(c.b);
}

function contrast(a: Rgba, b: Rgba): number {
  const la = luminance(a);
  const lb = luminance(b);
  const [hi, lo] = la > lb ? [la, lb] : [lb, la];
  return (hi + 0.05) / (lo + 0.05);
}

test.use({ locale: 'en-US' });

test('high-contrast theme meets the contrast contract', async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem('omnim.theme', 'high-contrast'));
  await page.goto('/projects');
  await page.getByRole('button', { name: /Open sample project/ }).click();
  await expect(page.locator('.title-bar')).toBeVisible({ timeout: 20_000 });

  const audit = await page.evaluate(() => {
    const root = document.documentElement;
    const body = getComputedStyle(document.body);
    const title = document.querySelector('.title-bar');
    const panel = document.querySelector('aside') ?? document.body;
    const borderProbe = document.querySelector('.three-viewer') ?? document.body;
    const button = document.querySelector('.title-bar button');
    const svg = document.querySelector('.title-bar svg');
    const tokens = (name: string) => getComputedStyle(root).getPropertyValue(name).trim();
    return {
      theme: root.dataset.theme,
      bodyBg: body.backgroundColor,
      bodyColor: body.color,
      panelBg: getComputedStyle(panel).backgroundColor,
      titleColor: getComputedStyle(title ?? document.body).color,
      border: getComputedStyle(borderProbe).borderColor,
      shadowMd: tokens('--shadow-md'),
      shadowLg: tokens('--shadow-lg'),
      accent: tokens('--accent'),
      focusRing: tokens('--focus-ring'),
      focusInner: tokens('--focus-ring-inner'),
      iconStroke: svg ? parseFloat(getComputedStyle(svg).strokeWidth) : 0,
      buttonOutline: button ? getComputedStyle(button).outlineColor : '',
    };
  });

  expect(audit.theme).toBe('high-contrast');

  const bodyBg = parseColor(audit.bodyBg);
  // Black surfaces, white text (contract rows 2).
  expect(bodyBg).toMatchObject({ r: 0, g: 0, b: 0 });
  expect(parseColor(audit.bodyColor)).toMatchObject({ r: 255, g: 255, b: 255 });
  expect(parseColor(audit.panelBg)).toMatchObject({ r: 0, g: 0, b: 0 });

  // Text ≥4.5:1 against the surface it sits on.
  expect(contrast(parseColor(audit.bodyColor), bodyBg)).toBeGreaterThanOrEqual(4.5);
  expect(contrast(parseColor(audit.titleColor), parseColor(audit.panelBg))).toBeGreaterThanOrEqual(4.5);
  // Accent is saturated and readable on black.
  expect(contrast(parseColor(audit.accent), bodyBg)).toBeGreaterThanOrEqual(4.5);
  // Borders ≥3:1 against black.
  expect(contrast(parseColor(audit.border), bodyBg)).toBeGreaterThanOrEqual(3);

  // Shadow tokens are disabled.
  expect(audit.shadowMd).toBe('none');
  expect(audit.shadowLg).toBe('none');

  // Focus ring: 2 px white with an inner black ring.
  expect(parseColor(audit.focusRing)).toMatchObject({ r: 255, g: 255, b: 255 });
  expect(parseColor(audit.focusInner)).toMatchObject({ r: 0, g: 0, b: 0 });
  await page.keyboard.press('Tab');
  const focusOutline = await page.evaluate(() => {
    const el = document.activeElement as HTMLElement | null;
    if (!el) return null;
    const cs = getComputedStyle(el);
    return { width: cs.outlineWidth, color: cs.outlineColor };
  });
  // Whatever the first tab stop is, the ring must be 2 px when focused.
  if (focusOutline) {
    expect(focusOutline.width).toBe('2px');
  }

  // Icon strokes are ≥1.5 px.
  expect(audit.iconStroke).toBeGreaterThanOrEqual(1.5);
});

test('prefers-contrast: more auto-applies high contrast without a stored choice', async ({ page }) => {
  await page.emulateMedia({ contrast: 'more' });
  await page.addInitScript(() => localStorage.removeItem('omnim.theme'));
  await page.goto('/projects');
  await expect
    .poll(async () => page.evaluate(() => document.documentElement.dataset.theme))
    .toBe('high-contrast');
});

test('an explicit stored choice wins over prefers-contrast: more', async ({ page }) => {
  await page.emulateMedia({ contrast: 'more' });
  await page.addInitScript(() => localStorage.setItem('omnim.theme', 'light'));
  await page.goto('/projects');
  await expect
    .poll(async () => page.evaluate(() => document.documentElement.dataset.theme))
    .toBe('light');
});
