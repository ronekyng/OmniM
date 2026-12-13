import { expect, test } from '@playwright/test';

/** SECURITY_PRIVACY §2 (UI-SEC-01) + TELEMETRY §7 (UI-TLM-06): the
 *  unauthenticated local service is declared on first launch and in the
 *  settings security tab; the about tab carries versions, license and an
 *  offline release-notes link; a non-loopback binding keeps a permanent
 *  warning banner. */

test.use({ locale: 'en-US' });

test('first launch banner declares the local unauthenticated service', async ({ page }) => {
  await page.goto('/projects');
  const banner = page.getByTestId('security-banner');
  await expect(banner).toBeVisible({ timeout: 10_000 });
  await expect(banner).toContainText('unauthenticated local service');
  await banner.getByRole('button', { name: 'Got it' }).click();
  await expect(banner).toHaveCount(0);
  // Dismissal persists across reloads.
  await page.reload();
  await expect(page.getByTestId('security-banner')).toHaveCount(0);
});

test('a non-loopback binding keeps a permanent warning without a dismiss button', async ({ page }) => {
  await page.route('**/api/system', (route) =>
    route.fulfill({
      status: 200,
      contentType: 'application/json',
      body: JSON.stringify({
        version: '0.1.0',
        host: '0.0.0.0',
        port: 3000,
        loopback: false,
        auth: 'none',
        data_dir: '/tmp/projects',
      }),
    }),
  );
  await page.goto('/projects');
  const banner = page.getByTestId('security-banner');
  await expect(banner).toBeVisible({ timeout: 10_000 });
  await expect(banner).toContainText('non-loopback');
  await expect(banner.getByRole('button')).toHaveCount(0);
});

test('settings dialog states bind/auth/data dir, copies diagnostics, and has about facts', async ({
  page,
  context,
}) => {
  await context.grantPermissions(['clipboard-read', 'clipboard-write']);
  await page.goto('/projects');
  await page.getByRole('button', { name: /Open sample project/ }).click();
  await expect(page.locator('.title-bar')).toBeVisible({ timeout: 20_000 });
  await page.getByRole('button', { name: 'Settings & about' }).click();

  const dialog = page.getByRole('dialog', { name: 'Settings' });
  await expect(dialog).toBeVisible();
  await dialog.getByRole('tab', { name: 'Security' }).click();
  await expect(dialog).toContainText('Bind address');
  await expect(dialog).toContainText('None (local only)');
  await expect(dialog).toContainText('Data directory');

  await dialog.getByRole('button', { name: 'Copy diagnostics summary' }).click();
  await expect(page.locator('.toast-container')).toContainText('Diagnostics summary copied');
  const clipboard = await page.evaluate(() => navigator.clipboard.readText());
  expect(clipboard).toContain('"auth": "none"');
  expect(clipboard).toContain('"loopback": true');

  await dialog.getByRole('tab', { name: 'About' }).click();
  await expect(dialog).toContainText('App version');
  // COMPATIBILITY §5 (UI-CMP-04): the unsupported-3D-mouse policy is stated.
  await expect(dialog.getByTestId('3d-mouse-policy')).toContainText('Not supported in this version');
  await expect(dialog).toContainText('AGPL-3.0');
  await expect(dialog.getByRole('link', { name: 'Release notes' })).toHaveAttribute('href', '/api/changelog');
  await expect(dialog.getByRole('link', { name: 'Release notes' })).toHaveAttribute('rel', 'noopener noreferrer');

  // The changelog route serves the embedded markdown (offline, no dead link).
  const changelog = await page.request.get('/api/changelog');
  expect(changelog.status()).toBe(200);
  expect(await changelog.text()).toContain('# Changelog');
});

test('the about tab opens from the command palette', async ({ page }) => {
  await page.goto('/projects');
  await page.keyboard.press('ControlOrMeta+K');
  await page.keyboard.type('About OmniM');
  await page.keyboard.press('Enter');
  const dialog = page.getByRole('dialog', { name: 'Settings' });
  await expect(dialog).toBeVisible();
  await expect(dialog.getByRole('tab', { name: 'About' })).toHaveAttribute('aria-selected', 'true');
});
