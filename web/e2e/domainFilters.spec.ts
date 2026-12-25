import AxeBuilder from '@axe-core/playwright';
import { expect, test } from '@playwright/test';

test.use({ locale: 'zh-CN' });

/** IA_SHELL §3.6 (8-5): domain panel search/category filters and
 *  domain-aware drag-to-place. */

async function openSample(page: import('@playwright/test').Page) {
  await page.goto('/projects');
  await page.locator('.sample-button').click();
  await expect(page.locator('.title-bar')).toBeVisible({ timeout: 20_000 });
}

test('domain panel filters components by search and category with clear action', async ({ page }) => {
  test.setTimeout(120_000);
  await openSample(page);

  // Building is the default active domain; clicking the switch opens its panel.
  await page.locator('.domain-switch', { hasText: '建筑' }).click();
  const panel = page.locator('.domain-panel');
  await expect(panel).toBeVisible();
  const items = panel.locator('.domain-panel-item');
  await expect(items.first()).toBeVisible({ timeout: 10_000 });
  const initialCount = await items.count();
  expect(initialCount).toBeGreaterThan(0);

  const search = panel.locator('.domain-panel-filter-input');
  await expect(search).toHaveAttribute('aria-label', '筛选构件');
  await search.fill('Door');
  await expect.poll(() => items.count()).toBeLessThan(initialCount);
  expect(await items.count()).toBeGreaterThan(0);

  await search.fill('zzzz-no-match');
  const noMatches = panel.locator('.domain-panel-no-matches');
  await expect(noMatches).toBeVisible();
  await expect(noMatches).toContainText('没有匹配的构件');
  await expect(items).toHaveCount(0);

  await noMatches.getByRole('button', { name: '清除筛选' }).click();
  await expect(search).toHaveValue('');
  await expect(items).toHaveCount(initialCount);

  const select = panel.locator('.domain-panel-filter-select');
  await expect(select).toHaveAttribute('aria-label', '按分类筛选');
  const options = select.locator('option');
  expect(await options.count()).toBeGreaterThan(1);
  const category = await options.nth(1).getAttribute('value');
  await select.selectOption(category!);
  await expect.poll(() => items.count()).toBeLessThan(initialCount);

  const axe = await new AxeBuilder({ page })
    .withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'])
    .analyze();
  const serious = axe.violations.filter((v) => v.impact === 'serious' || v.impact === 'critical');
  expect(serious.map((v) => v.id)).toEqual([]);
});

test('viewport rejects a drop from a different domain and accepts a matching one', async ({ page }) => {
  test.setTimeout(120_000);
  // Wait for the sample scene mesh + camera fit before synthesizing drops; the
  // drop handler raycasts against z=0 through the current camera matrix.
  const meshLoaded = page.waitForResponse(
    (resp) => resp.url().includes('/api/mesh') && resp.ok(),
    { timeout: 20_000 },
  );
  await openSample(page);
  await meshLoaded;
  await expect(page.locator('.three-viewer canvas').first()).toBeVisible({ timeout: 20_000 });
  await page.waitForTimeout(400);

  const statsBefore: { object_count: number } = await (await page.request.get('http://127.0.0.1:3100/api/stats')).json();
  const dropOnViewer = async (payload: Record<string, unknown>) => {
    await page.evaluate((data) => {
      const host = document.querySelector('.three-viewer');
      if (!host) throw new Error('viewer host missing');
      const rect = host.getBoundingClientRect();
      const dt = new DataTransfer();
      dt.setData('application/x-omnim-catalog', JSON.stringify(data));
      const event = new DragEvent('drop', {
        bubbles: true,
        cancelable: true,
        dataTransfer: dt,
        clientX: rect.left + rect.width / 2,
        clientY: rect.top + rect.height / 2,
      });
      host.dispatchEvent(event);
    }, payload);
  };

  const catalog: { id: string; domain: string; params: { name: string; default_value: number }[] }[] =
    await (await page.request.get('http://127.0.0.1:3100/api/catalog')).json();
  const buildingComp = catalog.find((c) => c.domain === 'building');
  expect(buildingComp).toBeTruthy();
  const defaultParams = Object.fromEntries(buildingComp!.params.map((p) => [p.name, p.default_value]));

  // Mechanical component while the active domain is building -> rejected + warning.
  await dropOnViewer({
    component_def_id: buildingComp!.id,
    instance_name: 'DnDropMismatch',
    params: defaultParams,
    domain: 'mechanical',
  });
  await expect(page.locator('.toast-item', { hasText: '无法放置' })).toBeVisible();
  const statsAfterReject: { object_count: number } = await (await page.request.get('http://127.0.0.1:3100/api/stats')).json();
  expect(statsAfterReject.object_count).toBe(statsBefore.object_count);

  // Matching domain payload -> instantiated at the cursor plane.
  await dropOnViewer({
    component_def_id: buildingComp!.id,
    instance_name: 'DnDropMatch',
    params: defaultParams,
    domain: 'building',
  });
  await expect
    .poll(async () => {
      const objects: { name?: string }[] = await (await page.request.get('http://127.0.0.1:3100/api/objects')).json();
      return objects.some((obj) => obj.name === 'DnDropMatch');
    }, { timeout: 10_000 })
    .toBe(true);
});
