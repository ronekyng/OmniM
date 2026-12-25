import { expect, test } from '@playwright/test';

test.use({ locale: 'zh-CN' });

/** Phase 8-4 (ASSEMBLY §1): BOM / quantity panel for Assembly containers. */

test('assembly BOM section lists parts; leaf objects have no BOM', async ({ page }) => {
  await page.goto('/projects');
  await page.locator('.sample-button').click();
  await expect(page.locator('.title-bar')).toBeVisible({ timeout: 20_000 });

  const catalog = (await (
    await page.request.get('http://127.0.0.1:3100/api/catalog')
  ).json()) as { id: string; name?: string }[];
  const def = catalog.find((c) => c.name === 'Steel-Beam-IPE');
  expect(def).toBeTruthy();
  const created = await page.request.post('http://127.0.0.1:3100/api/assemblies', {
    data: {
      name: 'BOM Assembly',
      skip_series_gate: true,
      parts: [
        { name: 'Comp-1', component_def_id: def!.id },
        { name: 'Box-1', shape: 'box', p1: 0.5, p2: 0.4, p3: 0.3 },
      ],
    },
  });
  expect(created.ok(), await created.text()).toBe(true);
  await page.reload();
  await expect(page.locator('.title-bar')).toBeVisible({ timeout: 20_000 });

  const tree = page.getByRole('tree', { name: /Object tree|对象树/ });

  // Select by data-node-id so the click always resolves to the container row.
  const objects = (await (await page.request.get('http://127.0.0.1:3100/api/objects')).json()) as { id: string; object_type: number; name?: string; parent_id?: string | null }[];
  // The <li> bounding box spans the whole subtree; click the row's own
  // label area so the pointer lands on the container, not a child row.
  const byType = (id: string) =>
    tree.locator(`[data-node-id="${id}"] > .tree-info`);

  // Assembly container: the panel shows the server's BOM rows verbatim.
  const assembly = objects.find((o) => o.name === 'BOM Assembly' && o.object_type === 401);
  if (!assembly) throw new Error('BOM Assembly row missing');

  // Leaf (the assembly's own Box-1 part): no BOM section.
  const leaf = objects.find((o) => o.parent_id === assembly.id && o.object_type === 400);
  if (leaf) {
    await byType(leaf.id).click();
    await page.waitForTimeout(400);
    await expect(page.getByRole('table', { name: /Bill of materials|物料清单/ })).toHaveCount(0);
  }
  const serverBom = await page
    .request
    .get(`http://127.0.0.1:3100/api/objects/${assembly.id}/bom`)
    .then((r) => r.json());
  const compRow = serverBom.rows.find((r: { name: string }) => r.name === 'Comp-1');
  const boxRow = serverBom.rows.find((r: { name: string }) => r.name === 'Box-1');
  expect(compRow.material_id).toBe('S355');
  expect(compRow.volume_m3).toBeGreaterThan(0);
  expect(compRow.bbox_volume_m3).toBeGreaterThan(compRow.volume_m3);
  expect(compRow.mass_kg).toBeGreaterThan(0);
  expect(boxRow.volume_m3).toBeCloseTo(0.06, 6);
  expect(boxRow.surface_area_m2).toBeCloseTo(0.94, 6);
  expect(boxRow.mass_kg).toBeNull();
  expect(serverBom.totals.total_volume_m3).toBeGreaterThan(compRow.volume_m3);
  expect(serverBom.totals.total_mass_kg).toBeNull();
  await byType(assembly.id).click({ timeout: 5_000 }).catch(() => {
    // After an inline rename the row is re-created; retry via the row li.
    return tree.locator(`[data-node-id="${assembly.id}"]`).click({ timeout: 5_000 });
  });
  const table = page.getByRole('table', { name: /Bill of materials|物料清单/ });
  await expect(table).toBeVisible({ timeout: 10_000 });
  const bodyRows = await table.getByRole('row').count();
  await expect
    .poll(async () => await table.getByRole('row').count())
    .toBe(serverBom.rows.length + 1, `rows ${JSON.stringify(serverBom)}`);
  expect(bodyRows).toBeGreaterThan(0);
  const headers = JSON.stringify(await table.locator('.bom-row-head').first().textContent());
  expect(headers).toContain('对象');
  expect(headers).toContain('体积 m³');
  expect(headers).toContain('质量 kg');
  // And the footer total mirrors the precise volume and bbox estimate.
  const footer = page.locator('.propsets-section small.hint', { hasText: '精确体积' });
  await expect(footer).toBeVisible();
  await expect(footer).toContainText('包围盒估算');
});
