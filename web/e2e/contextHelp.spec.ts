import { expect, test } from '@playwright/test';

/** TELEMETRY §7 (UI-TLM-06): `?` explains the focused panel/region, and the
 *  command palette explains the focused command — including why a disabled
 *  command cannot run. */

test.use({ locale: 'en-US' });

test('? explains the focused dock region', async ({ page }) => {
  await page.goto('/projects');
  await page.getByRole('button', { name: /Open sample project/ }).click();
  await expect(page.locator('.title-bar')).toBeVisible({ timeout: 20_000 });

  const tree = page.getByRole('tree', { name: 'Object tree' });
  await tree.getByRole('treeitem').first().click();
  await page.keyboard.press('?');
  await expect(page.locator('.toast-container')).toContainText('Object tree: arrow keys move');

  // Viewport region.
  await page.locator('.three-viewer').focus();
  await page.keyboard.press('?');
  await expect(page.locator('.toast-container')).toContainText('Viewport: click selects');

  // Title bar region (the status bar is not a tab stop; it is covered by the
  // generic fallback and the dock markers just like other read-only regions).
  await page.locator('.title-bar').getByRole('button', { name: 'Settings & about' }).focus();
  await page.keyboard.press('?');
  await expect(page.locator('.toast-container')).toContainText('Title bar: project name');
});

test('? in the palette explains a disabled command', async ({ page }) => {
  await page.goto('/projects');
  await page.getByRole('button', { name: /Open sample project/ }).click();
  await expect(page.locator('.title-bar')).toBeVisible({ timeout: 20_000 });

  await page.keyboard.press('ControlOrMeta+K');
  const palette = page.getByRole('dialog', { name: 'Command palette' });
  await expect(palette.getByRole('combobox', { name: 'Search commands' })).toBeFocused();
  await palette.getByRole('combobox', { name: 'Search commands' }).fill('Undo');
  // Undo is disabled on a fresh workspace.
  await expect(palette.getByRole('option', { name: /Undo/ })).toHaveAttribute('aria-disabled', 'true');
  await page.keyboard.press('?');
  await expect(page.locator('.toast-container')).toContainText('Nothing to undo');
  await page.keyboard.press('Escape');

  // Enabled command: `?` describes it instead of a disabled reason.
  await page.keyboard.press('ControlOrMeta+K');
  await palette.getByRole('combobox', { name: 'Search commands' }).fill('Describe scene');
  await page.keyboard.press('?');
  await expect(page.locator('.toast-container')).toContainText('Command "Describe scene" (Viewport)');
  await page.keyboard.press('Escape');
});

test('? typed into a text field is not hijacked', async ({ page }) => {
  await page.goto('/projects');
  await page.getByRole('button', { name: /Open sample project/ }).click();
  await expect(page.locator('.title-bar')).toBeVisible({ timeout: 20_000 });

  // The palette's combobox is a text field: `?` filters, it must not trigger
  // region help.
  await page.keyboard.press('ControlOrMeta+K');
  const combobox = page.getByRole('combobox', { name: 'Search commands' });
  await combobox.fill('?');
  await expect(combobox).toHaveValue('?');
  await page.keyboard.press('Escape');
});
