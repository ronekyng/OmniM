import { expect, test } from '@playwright/test';

/** COMPATIBILITY §4.1 (UI-CMP-03): the display matrix — four DPI scales and
 *  three viewport sizes. Invariants: nothing is clipped, docks never overlap
 *  the viewport, the canvas matches its host box, no horizontal overflow.
 *  Screenshots are attached as the archived evidence set. */

const WIDTH = 1280;
const HEIGHT = 800;

const DPI_LEVELS = [1, 1.25, 1.5, 2] as const;

for (const scale of DPI_LEVELS) {
  test.describe(`DPI ${Math.round(scale * 100)}%`, () => {
    test.use({ viewport: { width: WIDTH, height: HEIGHT }, deviceScaleFactor: scale });

    test(`layout stays unclipped at ${Math.round(scale * 100)}%`, async ({ page }) => {
      await page.goto('/projects');
      await page.getByRole('button', { name: /Open sample project/ }).click();
      await expect(page.locator('.title-bar')).toBeVisible({ timeout: 20_000 });
      await expect(page.locator('.three-viewer canvas').first()).toBeVisible({ timeout: 20_000 });

      const metrics = await page.evaluate(() => {
        const rect = (sel: string) => {
          const el = document.querySelector(sel);
          if (!el) return null;
          const r = el.getBoundingClientRect();
          return { left: r.left, right: r.right, top: r.top, bottom: r.bottom, width: r.width, height: r.height };
        };
        const buttons = Array.from(document.querySelectorAll('.title-bar button'));
        const clippedButtons = buttons.filter((b) => {
          const r = b.getBoundingClientRect();
          return r.right > window.innerWidth + 0.5 || r.left < -0.5;
        }).length;
        return {
          scrollWidth: document.scrollingElement?.scrollWidth ?? 0,
          clientWidth: document.scrollingElement?.clientWidth ?? 0,
          innerWidth: window.innerWidth,
          titleBar: rect('.title-bar'),
          sidebar: rect('.sidebar'),
          viewer: rect('.three-viewer'),
          canvas: rect('.three-viewer canvas'),
          clippedButtons,
          dpr: window.devicePixelRatio,
        };
      });

      // No horizontal overflow: nothing is clipped at this DPI.
      expect(metrics.scrollWidth).toBeLessThanOrEqual(metrics.clientWidth + 1);
      expect(metrics.clippedButtons).toBe(0);
      expect(metrics.titleBar).not.toBeNull();
      expect(metrics.titleBar!.right).toBeLessThanOrEqual(metrics.innerWidth + 0.5);
      expect(metrics.dpr).toBeCloseTo(scale, 2);

      // Docks never overlap the viewport region.
      if (metrics.sidebar && metrics.viewer) {
        expect(metrics.sidebar.right).toBeLessThanOrEqual(metrics.viewer.left + 1);
      }

      // The canvas tracks its host box (within a device-pixel rounding).
      if (metrics.canvas && metrics.viewer) {
        expect(Math.abs(metrics.canvas.width - metrics.viewer.width)).toBeLessThanOrEqual(2);
        expect(Math.abs(metrics.canvas.height - metrics.viewer.height)).toBeLessThanOrEqual(2);
      }

      await test.info().attach(`dpi-${Math.round(scale * 100)}.png`, {
        body: await page.screenshot(),
        contentType: 'image/png',
      });
    });
  });
}

// Browser zoom is approximated by the effective CSS-pixel viewport (zoom 80%
// ⇒ a 1/0.8 wider viewport; zoom 200% ⇒ half), which is what reflow reacts to.
const VIEWPORTS = [
  { width: 1024, height: 768, label: '1024x768' },
  { width: 1280, height: 800, label: '1280x800' },
  { width: 1440, height: 900, label: '1440x900' },
  { width: 1600, height: 1000, label: '1600x1000-zoom80' },
  { width: 640, height: 480, label: '640x480-zoom200' },
] as const;

for (const size of VIEWPORTS) {
  test.describe(`viewport ${size.label}`, () => {
    test.use({ viewport: { width: size.width, height: size.height } });

    test(`reflows without overlap at ${size.label}`, async ({ page }) => {
      await page.goto('/projects');
      await page.getByRole('button', { name: /Open sample project/ }).click();
      await expect(page.locator('.title-bar')).toBeVisible({ timeout: 20_000 });
      await expect(page.locator('.three-viewer canvas').first()).toBeVisible({ timeout: 20_000 });

      const info = await page.evaluate(() => {
        const r = (sel: string) => {
          const el = document.querySelector(sel);
          return el ? el.getBoundingClientRect().toJSON() : null;
        };
        return {
          scrollWidth: document.scrollingElement?.scrollWidth ?? 0,
          clientWidth: document.scrollingElement?.clientWidth ?? 0,
          sidebar: r('.sidebar'),
          viewer: r('.viewer-content'),
          rightPanel: r('.right-panel'),
        };
      });
      expect(info.scrollWidth).toBeLessThanOrEqual(info.clientWidth + 1);
      if (info.sidebar && info.viewer) {
        expect(info.sidebar.right).toBeLessThanOrEqual(info.viewer.left + 1);
      }
      if (info.rightPanel && info.viewer) {
        expect(info.rightPanel.left + 1).toBeGreaterThanOrEqual(info.viewer.right);
      }

      await test.info().attach(`viewport-${size.label}.png`, {
        body: await page.screenshot(),
        contentType: 'image/png',
      });
    });
  });
}
