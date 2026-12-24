import { expect, test } from '@playwright/test';

/** A11Y §9 (UI-A11Y-08): dedicated polite/assertive live regions announce
 *  creation, selection, save success and save failure independently of toasts. */

test.use({ locale: 'en-US' });

test('live regions announce creation, selection, save and failures', async ({ page }) => {
  await page.goto('/projects');
  await page.locator('.sample-button').click();
  await expect(page.locator('.title-bar')).toBeVisible({ timeout: 20_000 });

  const polite = page.getByTestId('a11y-live-polite');
  const assertive = page.getByTestId('a11y-live-assertive');
  await expect(polite).toHaveAttribute('role', 'status');
  await expect(polite).toHaveAttribute('aria-live', 'polite');
  await expect(assertive).toHaveAttribute('role', 'alert');
  await expect(assertive).toHaveAttribute('aria-live', 'assertive');

  // Selection: single announces type/name; multi announces the count.
  await page.locator('.tree-node', { hasText: 'Ground Floor' }).first().click();
  await expect(polite).toContainText('Ground Floor');
  await page.locator('.tree-node', { hasText: 'Level 1' }).first().click({ modifiers: ['ControlOrMeta'] });
  await expect(polite).toContainText('2 objects selected');

  // Object creation.
  await page.getByRole('tab', { name: 'Grids' }).click();
  await page.getByLabel('Name').fill('Announce Storey');
  await page.getByLabel('Elevation (m)').fill('4.2');
  await page.getByRole('button', { name: 'Add storey' }).click();
  await expect(polite).toContainText('Announce Storey created', { timeout: 10_000 });

  // Save success on the polite channel.
  await page.keyboard.press('ControlOrMeta+S');
  await expect(polite).toContainText(/Project saved at \d{2}:\d{2}:\d{2}/, { timeout: 10_000 });

  // Save failure on the assertive channel with the reason.
  await page.route('**/api/project/save', (route) =>
    route.fulfill({ status: 500, contentType: 'text/plain', body: 'disk full' }),
  );
  await page.keyboard.press('ControlOrMeta+S');
  await expect(assertive).toContainText('Save failed:', { timeout: 10_000 });
  await expect(assertive).toContainText('disk full');
  await expect(assertive).toContainText('Changes remain in memory.');
  await page.unroute('**/api/project/save');
});

test('error boundary announces assertively on the dedicated alert region', async ({ page }) => {
  await page.addInitScript(() => sessionStorage.setItem('omnim.crashTest', 'panel'));
  await page.goto('/projects');
  await page.locator('.sample-button').click();
  await expect(page.locator('.title-bar')).toBeVisible({ timeout: 20_000 });
  const assertive = page.getByTestId('a11y-live-assertive');
  await expect(assertive).toContainText('This panel failed to load', { timeout: 10_000 });
  await expect(assertive).toContainText('Retry or reload the page');
});
