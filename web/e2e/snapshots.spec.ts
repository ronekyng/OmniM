import { readFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';

/** DATA_INTEGRITY §7 (UI-DAT-10): a replace import takes a named snapshot;
 *  project settings lists it, restore always offers Save-as first, and the
 *  restore itself is one undo step. */

test.use({ locale: 'en-US' });

const API = 'http://127.0.0.1:3100';

test('replace import snapshot is listed and restorable with undo', async ({ page }) => {
  const created = await page.request.post(`${API}/api/project/new`, {
    data: { name: 'Snapshot Fixture', sample: true },
  });
  expect(created.ok()).toBeTruthy();
  const before = (await (await page.request.get(`${API}/api/objects`)).json()) as unknown[];
  const beforeCount = before.length;

  const imported = await page.request.post(`${API}/api/import/ifc?mode=replace`, {
    data: readFileSync('../fixtures/ifc/test_building.ifc', 'utf-8'),
  });
  expect(imported.ok()).toBeTruthy();
  const afterImport = (await (await page.request.get(`${API}/api/objects`)).json()) as unknown[];
  expect(afterImport.length).not.toBe(beforeCount);

  await page.goto('/');
  await expect(page.locator('.title-bar')).toBeVisible({ timeout: 20_000 });
  await page.getByRole('button', { name: 'Project settings' }).click();
  const meta = page.getByRole('dialog', { name: 'Project settings' });
  await expect(meta).toBeVisible();
  const item = meta.getByTestId('snapshot-item').first();
  await expect(item).toContainText('Replace import');

  // Restore always offers Save-as before replacing the session.
  await item.getByRole('button', { name: 'Restore…' }).click();
  const restore = page.getByRole('dialog', { name: 'Restore snapshot' });
  await expect(restore).toBeVisible();
  await expect(restore.getByRole('button', { name: 'Save as first…' })).toBeVisible();
  await restore.getByRole('button', { name: 'Restore', exact: true }).click();
  await expect(meta).toHaveCount(0);

  const restored = (await (await page.request.get(`${API}/api/objects`)).json()) as unknown[];
  expect(restored.length).toBe(beforeCount);

  // The restore is one undo step back to the imported state.
  const undo = await page.request.post(`${API}/api/undo`);
  expect(undo.ok()).toBeTruthy();
  const undone = (await (await page.request.get(`${API}/api/objects`)).json()) as unknown[];
  expect(undone.length).toBe(afterImport.length);
});
