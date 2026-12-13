import { writeFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';

/** DATA_INTEGRITY §2.4 (UI-DAT-09): a project whose catalog references cannot
 *  be resolved shows an informational banner at open; "Locate…" relinks a
 *  missing external series file, and "Continue read-only" dismisses the
 *  report without blocking editing. */

test.use({ locale: 'en-US' });

const API = 'http://127.0.0.1:3100';
const ROOT = '/tmp/opencode/omnim-e2e';

test('unresolved dependencies are reported at open and can be relinked', async ({ page }) => {
  const created = await page.request.post(`${API}/api/project/new`, {
    data: { name: 'Dependency Fixture', sample: true },
  });
  expect(created.ok()).toBeTruthy();

  const current = (await (await page.request.get(`${API}/api/project/current`)).json()) as {
    path: string;
  };
  const project = (await (await page.request.get(`${API}/api/project`)).json()) as {
    objects: { objects: Record<string, Record<string, unknown>> };
    external_series_refs: unknown[];
  };
  const objectId = Object.keys(project.objects.objects)[0];
  project.objects.objects[objectId].catalog_ref = {
    component_def_id: 'missing-definition-id',
    series_id: 'missing-series-id',
    selector_path: [],
    param_values: {},
  };
  project.external_series_refs = [
    {
      id: 'missing-series-id',
      name: 'Missing Standard',
      source: 'standalone',
      path: 'missing-standard.omnimseries',
    },
  ];
  writeFileSync(current.path, JSON.stringify(project));

  const opened = await page.request.post(`${API}/api/project/open`, { data: { path: current.path } });
  expect(opened.ok()).toBeTruthy();

  await page.goto('/');
  const banner = page.getByTestId('dependency-banner');
  await expect(banner).toBeVisible({ timeout: 20_000 });
  await expect(banner).toContainText('1 series missing');
  await expect(banner).toContainText('Missing Standard');
  await expect(banner).toContainText('1 component definition(s) unresolved');
  await expect(banner).toContainText('1 external series file(s) missing');

  // Relink the missing series from a freshly written standalone file.
  const seriesPath = `${ROOT}/recovered-standard.omnimseries`;
  writeFileSync(
    seriesPath,
    JSON.stringify({
      series: {
        'missing-series-id': {
          id: 'missing-series-id',
          name: 'Recovered Standard',
          description: '',
          domain: '',
          standard_reference: '',
          root_selector: null,
          applicable_phases: [],
          metadata: {},
          source: 'external',
        },
      },
    }),
  );
  await banner.getByRole('button', { name: 'Locate…' }).click();
  const dialog = page.getByRole('dialog', { name: 'Locate series file' });
  await expect(dialog).toBeVisible();
  await dialog.getByLabel('Locate series file').fill(seriesPath);
  await dialog.getByRole('button', { name: 'Load' }).click();

  // The series and its file resolve; the missing definition remains.
  await expect(banner).not.toContainText('series missing', { timeout: 10_000 });
  await expect(banner).not.toContainText('external series file(s) missing');
  await expect(banner).toContainText('1 component definition(s) unresolved');

  // Continue read-only just dismisses the informational report.
  await banner.getByRole('button', { name: 'Continue read-only' }).click();
  await expect(banner).toHaveCount(0);
});

test('a fully resolved project shows no dependency banner', async ({ page }) => {
  await page.goto('/projects');
  await page.locator('.sample-button').click();
  await expect(page.locator('.title-bar')).toBeVisible({ timeout: 20_000 });
  await expect(page.getByTestId('dependency-banner')).toHaveCount(0);
});
