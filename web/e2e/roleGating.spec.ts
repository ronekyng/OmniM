import { expect, test, type Page } from '@playwright/test';

/** SECURITY_PRIVACY §3 (UI-SEC-02): the UI hides commands above the current
 *  role (never shows them disabled) and ignores role-gated shortcuts. */

test.use({ locale: 'en-US' });

async function openWorkspaceAs(page: Page, role: 'viewer' | 'modeler' | 'admin') {
  await page.route('**/api/system', (route) =>
    route.fulfill({
      status: 200,
      contentType: 'application/json',
      body: JSON.stringify({
        version: 'test',
        host: '127.0.0.1',
        port: 3100,
        loopback: true,
        auth: 'none',
        role,
        data_dir: '/tmp/opencode/omnim-e2e',
      }),
    }),
  );
  await page.goto('/projects');
  await page.locator('.sample-button').click();
  await expect(page.locator('.title-bar')).toBeVisible({ timeout: 20_000 });
}

test('viewer sees only read-only commands and mutating shortcuts are ignored', async ({ page }) => {
  let saveCalls = 0;
  page.on('request', (req) => {
    if (req.url().includes('/api/project/save')) saveCalls += 1;
  });
  await openWorkspaceAs(page, 'viewer');

  // Mutating title-bar controls are hidden; read-only controls remain.
  await expect(page.locator('.title-bar').getByRole('button', { name: 'Save', exact: true })).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Project settings' })).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Project settings' })).toHaveCount(0);
  await expect(page.locator('.title-bar').getByRole('button', { name: 'Save as' })).toHaveCount(0);

  await page.keyboard.press('ControlOrMeta+K');
  const palette = page.getByRole('dialog', { name: /Command palette|命令面板/ });
  const search = palette.getByRole('combobox');
  await search.fill('Save project');
  await expect(palette.getByRole('option', { name: /Save project/ })).toHaveCount(0);
  await search.fill('Fit view');
  await expect(palette.getByRole('option', { name: /Fit view/ })).toBeVisible();
  await page.keyboard.press('Escape');

  // The save shortcut is ignored for viewers (no request, no server 403).
  await page.keyboard.press('ControlOrMeta+S');
  await page.waitForTimeout(300);
  expect(saveCalls).toBe(0);
});

test('modeler sees modeling commands but not admin-only diagnostics/settings', async ({ page }) => {
  await openWorkspaceAs(page, 'modeler');
  await expect(page.locator('.title-bar').getByRole('button', { name: 'Save', exact: true })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Project settings' })).toHaveCount(0);

  await page.keyboard.press('ControlOrMeta+K');
  const palette = page.getByRole('dialog', { name: /Command palette|命令面板/ });
  const search = palette.getByRole('combobox');
  await search.fill('Save project');
  await expect(palette.getByRole('option', { name: /Save project/ })).toBeVisible();
  await search.fill('Export diagnostics');
  await expect(palette.getByRole('option', { name: /Export diagnostics/ })).toHaveCount(0);
  await page.keyboard.press('Escape');
});
