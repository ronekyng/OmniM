import { expect, test } from '@playwright/test';

/** COMPATIBILITY §3 (UI-CMP-02): without a WebGL2 context the viewport is
 *  blocked with a non-white screen that states the requirement, the detected
 *  GPU and offers a diagnostics export — never a silent 2D fallback. */

test.use({ locale: 'en-US' });

test('missing WebGL2 blocks the viewport with diagnostics', async ({ page }) => {
  // Force the capability failure before the app boots.
  await page.addInitScript(() => {
    const original = HTMLCanvasElement.prototype.getContext;
    // @ts-expect-error test shim: narrowed signature is fine for the app paths
    HTMLCanvasElement.prototype.getContext = function (type: string, ...args: unknown[]) {
      if (type === 'webgl2') return null;
      return original.call(this, type, ...args);
    };
  });

  await page.goto('/projects');
  await page.getByRole('button', { name: /Open sample project/ }).click();

  const blocked = page.getByTestId('webgl2-blocked');
  await expect(blocked).toBeVisible({ timeout: 20_000 });
  await expect(page.getByRole('heading', { name: '3D viewport unavailable' })).toBeVisible();
  await expect(blocked).toContainText('WebGL2');
  await expect(blocked).toContainText('Detected GPU:');

  // No scene canvas was built: the app never silently degrades.
  await expect(page.locator('.three-viewer canvas')).toHaveCount(0);

  // Diagnostics export: the payload is visible and downloads as JSON.
  const pre = blocked.locator('pre.gpu-diagnostics');
  await expect(pre).toContainText('"webgl2": false');
  const downloadPromise = page.waitForEvent('download');
  await blocked.getByRole('button', { name: 'Export diagnostics' }).click();
  const download = await downloadPromise;
  expect(download.suggestedFilename()).toBe('omnim-diagnostics.json');
});

test('a present WebGL2 context builds the scene', async ({ page }) => {
  await page.goto('/projects');
  await page.getByRole('button', { name: /Open sample project/ }).click();
  await expect(page.locator('.title-bar')).toBeVisible({ timeout: 20_000 });
  await expect(page.getByTestId('webgl2-blocked')).toHaveCount(0);
  await expect(page.locator('.three-viewer canvas').first()).toBeVisible({ timeout: 20_000 });
});
