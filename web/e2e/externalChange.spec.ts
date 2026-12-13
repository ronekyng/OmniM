import { readFileSync, rmSync, writeFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';

/** DATA_INTEGRITY §6 (UI-DAT-08): an external modification is detected on
 *  focus, the workspace goes read-only with a banner, saving is refused, and
 *  the documented recoveries work (reload from disk / save as / missing file).
 *  One sequential test: the backend project state is shared across tests. */

test.use({ locale: 'en-US' });

test('external change and deletion make the workspace read-only with recovery', async ({ page }) => {
  await page.goto('/projects');
  await page.locator('.sample-button').click();
  await expect(page.locator('.title-bar')).toBeVisible({ timeout: 20_000 });
  // Persist once so a tracked file exists.
  await page.keyboard.press('ControlOrMeta+S');
  await page.waitForTimeout(800);

  const current = (await (await page.request.get('http://127.0.0.1:3100/api/project/current')).json()) as {
    path?: string;
  };
  expect(current.path).toBeTruthy();
  const path = current.path as string;

  const save = page.locator('.title-bar').getByRole('button', { name: 'Save', exact: true });
  const banner = page.getByTestId('external-change-banner');
  await expect(save).toBeEnabled();

  // ── External write: append JSON whitespace (still a valid project file).
  writeFileSync(path, readFileSync(path, 'utf-8') + '\n');
  await page.evaluate(() => window.dispatchEvent(new Event('focus')));
  await expect(banner).toBeVisible({ timeout: 10_000 });
  await expect(banner).toContainText('changed on disk');
  await expect(save).toBeDisabled();

  // The palette Save command is disabled too.
  await page.keyboard.press('ControlOrMeta+K');
  const palette = page.getByRole('dialog', { name: /Command palette/ });
  await palette.getByRole('combobox').fill('Save project');
  await expect(palette.getByRole('option', { name: /Save project/ }).first()).toHaveAttribute('aria-disabled', 'true');
  await page.keyboard.press('Escape');

  // Recovery 1: reload from disk clears the banner and re-enables saving.
  await banner.getByRole('button', { name: 'Reload from disk' }).click();
  await expect(banner).toHaveCount(0, { timeout: 10_000 });
  await expect(save).toBeEnabled();

  // Recovery 2: a second external change offers Save as….
  writeFileSync(path, readFileSync(path, 'utf-8') + '\n');
  await page.evaluate(() => window.dispatchEvent(new Event('focus')));
  await expect(banner).toBeVisible({ timeout: 10_000 });
  await banner.getByRole('button', { name: 'Save as…' }).click();
  await expect(page.getByRole('dialog', { name: 'Save project as' })).toBeVisible();
  await page.keyboard.press('Escape');

  // ── Missing file: the banner switches to the deletion copy and only offers
  // Save as (reload cannot resurrect a deleted file).
  rmSync(path);
  await page.evaluate(() => window.dispatchEvent(new Event('focus')));
  await expect(banner).toContainText('deleted', { timeout: 10_000 });
  await expect(banner.getByRole('button', { name: 'Reload from disk' })).toHaveCount(0);
  await expect(banner.getByRole('button', { name: 'Save as…' })).toBeVisible();
});
