import { expect, test } from '@playwright/test';

/** FEEDBACK_ERRORS §5.2/§5.4 (UI-FBK-04): user-visible errors carry the
 *  four-part structure — title, reason, recovery and expandable details with
 *  the catalogue code — and every code exists in ERROR_CODES.md (enforced by
 *  `check_ui_contracts.py --only errors`). */

test.use({ locale: 'en-US' });

test('a save failure shows title, reason, recovery and the coded details', async ({ page, context }) => {
  await context.grantPermissions(['clipboard-read', 'clipboard-write']);
  await page.goto('/projects');
  await page.locator('.sample-button').click();
  await expect(page.locator('.title-bar')).toBeVisible({ timeout: 20_000 });

  // Force the write to fail.
  await page.route('**/api/project/save', (route) =>
    route.fulfill({ status: 500, contentType: 'text/plain', body: 'disk error' }),
  );
  await page.keyboard.press('ControlOrMeta+S');

  const toast = page.locator('.toast-item.error').first();
  await expect(toast).toBeVisible({ timeout: 10_000 });
  // 1. Title
  await expect(toast.locator('.toast-message')).toHaveText('Save failed');
  // 2. Reason
  await expect(toast.locator('.toast-reason')).toContainText('500');
  // 3. Recovery
  await expect(toast.locator('.toast-recovery')).toContainText('still in memory');
  // 4. Details: catalogue code, expandable, copyable.
  const details = toast.locator('details.toast-details');
  await expect(details.locator('summary code')).toHaveText('OMNI-IO-0004');
  await details.locator('summary').click();
  await expect(details.locator('pre')).toContainText('500');
  await details.getByRole('button', { name: 'Copy details' }).click();
  const clip = await page.evaluate(() => navigator.clipboard.readText());
  expect(clip).toContain('OMNI-IO-0004');
});
