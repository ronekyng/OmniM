import { expect, test } from '@playwright/test';

/** I18N_L10N §8 (UI-I18N-07): RTL readiness — directional icons mirror through
 *  the `data-dir` hook and numeric readouts stay LTR with bidi isolation. RTL
 *  itself is not a delivered locale; this locks the structural hooks. */

test.use({ locale: 'en-US' });

test('directional icons mirror and numbers stay LTR under dir=rtl', async ({ page }) => {
  await page.goto('/projects');
  await page.locator('.sample-button').click();
  await expect(page.locator('.title-bar')).toBeVisible({ timeout: 20_000 });

  // A directional icon exists and carries the hook.
  const undoIcon = page.locator('.main-toolbar [data-dir="ltr"]').first();
  await expect(undoIcon).toHaveCount(1);

  // Numeric readout is isolated LTR even inside an RTL document.
  await page.evaluate(() => {
    document.documentElement.dir = 'rtl';
  });
  const transform = await undoIcon.evaluate((el) => getComputedStyle(el).transform);
  expect(transform).not.toBe('none');

  const coords = page.locator('.status-coords').first();
  const bidi = await coords.evaluate((el) => {
    const cs = getComputedStyle(el);
    return { direction: cs.direction, unicodeBidi: cs.unicodeBidi };
  });
  expect(bidi.direction).toBe('ltr');
  expect(bidi.unicodeBidi).toContain('isolate');

  await page.evaluate(() => {
    document.documentElement.dir = 'ltr';
  });
});
