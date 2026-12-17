import { expect, test } from '@playwright/test';

/** COMPATIBILITY §2 (UI-CMP-01): the supported browser matrix — Chromium,
 *  Firefox and WebKit each complete the core workspace journey on real
 *  engines. Run with `npm run test:matrix`. */

test.use({ locale: 'en-US' });

test('supported browser core journey', async ({ page, browserName }, testInfo) => {
  const pageErrors: string[] = [];
  page.on('pageerror', (err) => pageErrors.push(err.message));

  await page.goto('/projects');
  await expect(page.getByRole('heading', { name: /OmniM (Projects|项目)/ })).toBeVisible({
    timeout: 20_000,
  });
  await page.locator('.sample-button').click();
  await expect(page.locator('.title-bar')).toBeVisible({ timeout: 30_000 });

  // Either the 3D viewport mounts or the explicit WebGL2 block screen
  // (COMPATIBILITY §3) is shown — never a blank workspace.
  const viewport = page
    .getByRole('application', { name: /3D viewport|3D 视口/ })
    .or(page.getByTestId('webgl2-blocked'));
  await expect(viewport).toBeVisible({ timeout: 20_000 });

  const tree = page.getByRole('tree', { name: /Object tree|对象树/ });
  await expect(tree).toBeVisible();
  await tree.getByRole('treeitem').first().click();
  await expect(page.locator('.status-selection')).not.toHaveText('No selection');

  await page.keyboard.press('ControlOrMeta+K');
  const palette = page.getByRole('dialog', { name: /Command palette|命令面板/ });
  await expect(palette).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(palette).toHaveCount(0);

  const themeBefore = await page.locator('html').getAttribute('data-theme');
  const themeButton = page.locator('.title-bar button[aria-label^="Switch to"]').first();
  await expect(themeButton).toBeVisible();
  await themeButton.click();
  const themeAfter = await page.locator('html').getAttribute('data-theme');
  expect(themeAfter).not.toBeNull();
  expect(themeAfter).not.toBe(themeBefore);
  await page.reload();
  await expect(page.locator('.title-bar')).toBeVisible({ timeout: 30_000 });
  await expect(page.locator('html')).toHaveAttribute('data-theme', themeAfter!);

  await testInfo.attach(`matrix-${browserName}`, {
    body: await page.screenshot(),
    contentType: 'image/png',
  });
  expect(pageErrors, `${browserName} page errors`).toEqual([]);
});
