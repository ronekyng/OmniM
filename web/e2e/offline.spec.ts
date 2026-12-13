import { expect, test } from '@playwright/test';

/** COMPATIBILITY §6 (UI-CMP-06): network degradation is honest — a blocking
 *  screen with retry when the service is unreachable at startup, a persistent
 *  banner plus disabled saves during a session drop, and an automatic backoff
 *  retry loop. No offline edit queue. */

test.use({ locale: 'en-US' });

test('startup without the service shows the blocking screen with retry', async ({ page }) => {
  await page.route('**/api/**', (route) => route.abort());
  await page.goto('/projects');
  const blocked = page.getByTestId('service-blocked');
  await expect(blocked).toBeVisible({ timeout: 10_000 });
  await expect(blocked).toContainText('Cannot reach the local OmniM service');
  await expect(blocked.getByRole('button', { name: 'Retry connection' })).toBeVisible();

  // Service comes back: retry recovers the app.
  await page.unroute('**/api/**');
  await blocked.getByRole('button', { name: 'Retry connection' }).click();
  await expect(page.getByRole('button', { name: /Open sample project/ })).toBeVisible({ timeout: 15_000 });
});

test('a session drop shows the banner and disables saving', async ({ page, context }) => {
  await page.goto('/projects');
  await page.getByRole('button', { name: /Open sample project/ }).click();
  await expect(page.locator('.title-bar')).toBeVisible({ timeout: 20_000 });

  // Save is enabled while connected (it may be a no-op save, but clickable).
  const save = page.locator('.title-bar').getByRole('button', { name: 'Save', exact: true });
  await expect(save).toBeEnabled();

  await context.setOffline(true);
  await expect(page.getByTestId('offline-banner')).toBeVisible({ timeout: 15_000 });
  await expect(page.getByTestId('offline-banner')).toContainText('Disconnected');
  await expect(save).toBeDisabled();

  // The palette's Save command is disabled too.
  await page.keyboard.press('ControlOrMeta+K');
  const palette = page.getByRole('dialog', { name: 'Command palette' });
  await palette.getByRole('combobox', { name: 'Search commands' }).fill('Save project');
  await expect(palette.getByRole('option', { name: /Save project/ }).first()).toHaveAttribute('aria-disabled', 'true');
  await page.keyboard.press('Escape');

  // Reconnect: banner clears and the save button comes back.
  await context.setOffline(false);
  await expect(page.getByTestId('offline-banner')).toHaveCount(0, { timeout: 15_000 });
  await expect(save).toBeEnabled();
});
