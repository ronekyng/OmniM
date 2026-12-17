import { expect, test } from '@playwright/test';
import { writeFileSync } from 'node:fs';

/** UI-A11Y-05 review aid: exercises the 10 manual-review scenarios and writes
 *  the captured accessibility-tree snapshots + text alternatives to
 *  `/tmp/opencode/a11y-snapshots.json`. The spec asserts the key landmarks
 *  exist; a human reviewer still signs the screen-reader experience. */
test.use({ locale: 'en-US' });

test('captures aria snapshots for the manual review', async ({ page }) => {
  const out: Record<string, unknown> = {
    generatedAt: new Date().toISOString(),
    locale: 'en-US',
    scenarios: {} as Record<string, unknown>,
  };
  const scenarios = out.scenarios as Record<string, unknown>;
  const snap = async (locator: import('@playwright/test').Locator) =>
    (await locator.count()) > 0 ? await locator.first().ariaSnapshot() : '';
  const text = async (locator: import('@playwright/test').Locator) =>
    (await locator.count()) > 0 ? ((await locator.first().textContent()) ?? '').trim() : '';

  // 1. Project home.
  await page.goto('/projects');
  await expect(page.locator('.projects-page')).toBeVisible();
  scenarios['1_projects_home'] = {
    tree: await page.locator('.projects-page').ariaSnapshot(),
  };

  // 2. Enter workspace.
  await page.locator('.sample-button').click();
  await expect(page.locator('.title-bar')).toBeVisible({ timeout: 20_000 });

  // Seed geometry so the viewport description has a non-zero object count.
  await page.request.post('http://127.0.0.1:3100/api/genrule', {
    data: { genrule: 'wall', name: 'A11yWall', length: 5, height: 3, core_thickness: 0.2, finish_thickness: 0.02 },
  });
  await page.reload();
  await expect(page.locator('.title-bar')).toBeVisible({ timeout: 20_000 });
  await expect(page.getByRole('application', { name: /3D viewport|3D 视口/ })).toBeVisible({ timeout: 10_000 });

  scenarios['2_workspace_enter'] = {
    titleBar: await snap(page.locator('.title-bar')),
    mainToolbar: await snap(page.locator('.main-toolbar')),
  };

  // 3. Object tree keyboard movement and selection state.
  const tree = page.getByRole('tree', { name: /Object tree|对象树/ });
  await expect(tree).toBeVisible();
  const firstItem = tree.getByRole('treeitem').first();
  await firstItem.focus();
  await page.keyboard.press('ArrowDown');
  scenarios['3_tree'] = {
    tree: await tree.ariaSnapshot(),
    focusedRole: await page.evaluate(() => (document.activeElement as HTMLElement | null)?.getAttribute('role')),
  };

  // 4. Viewport text alternative (count/camera/storey) + description.
  const viewport = page.getByRole('application', { name: /3D viewport|3D 视口/ });
  scenarios['4_viewport'] = {
    description: await text(page.locator('#viewport-description')),
    tree: await viewport.ariaSnapshot(),
  };

  // 5. Describe scene via command palette (notification region).
  await page.keyboard.press('ControlOrMeta+K');
  const palette = page.getByRole('dialog', { name: /Command palette|命令面板/ });
  await palette.getByRole('combobox').fill('Describe scene');
  await page.keyboard.press('Enter');
  await page.waitForTimeout(300);
  scenarios['5_describe_scene'] = {
    statusRegion: await text(page.locator('.toast-container')),
    livePolite: await text(page.getByTestId('a11y-live-polite')),
  };

  // 6. Properties panel for the selected object.
  await tree.getByRole('treeitem', { name: /Ground Floor|Level 1|A11yWall/ }).first().click();
  const properties = page.locator('.properties-panel').first();
  await expect(properties.locator('.panel-header h3')).toBeVisible({ timeout: 10_000 });
  scenarios['6_properties'] = {
    tree: await properties.ariaSnapshot(),
  };

  // 7. Creation form (open via command palette with no selection; fields
  // include labels/units).
  await page.keyboard.press('Escape');
  await page.waitForTimeout(100);
  await page.keyboard.press('ControlOrMeta+K');
  await palette.getByRole('combobox').fill('Create storey');
  await page.keyboard.press('Enter');
  await page.waitForTimeout(300);
  scenarios['7_create_form'] = {
    tree: await snap(page.locator('.properties-panel')),
    labels: await page.locator('.properties-panel [aria-label]').evaluateAll((els) =>
      els.map((el) => el.getAttribute('aria-label')),
    ),
  };
  await page.keyboard.press('Escape');
  await page.waitForTimeout(150);

  // 8. Leave guard dialog after making the session dirty.
  await page.getByRole('tab', { name: 'Grids' }).click();
  const gridPanel = page.locator('.grid-panel');
  await gridPanel.getByLabel('Name').fill('A11y Storey');
  await gridPanel.getByLabel('Elevation (m)').fill('3.2');
  await gridPanel.getByRole('button', { name: 'Add storey' }).click();
  await expect(page.getByTestId('a11y-live-polite')).toContainText('A11y Storey created', { timeout: 10_000 });
  await page.locator('.title-project').click();
  const leave = page.getByRole('alertdialog');
  await expect(leave).toBeVisible();
  scenarios['8_leave_guard'] = {
    tree: await leave.ariaSnapshot(),
    focused: await page.evaluate(() => document.activeElement?.textContent?.trim() ?? ''),
  };
  await page.keyboard.press('Escape');
  await expect(leave).toHaveCount(0);

  // 9. Notifications: save success and failure announce on the live regions.
  await page.keyboard.press('ControlOrMeta+S');
  await expect(page.getByTestId('a11y-live-polite')).toContainText(/Project saved at \d{2}:\d{2}:\d{2}/, {
    timeout: 10_000,
  });
  const savedPolite = await text(page.getByTestId('a11y-live-polite'));
  await page.route('**/api/project/save', (route) =>
    route.fulfill({ status: 500, contentType: 'text/plain', body: 'disk error' }),
  );
  await page.keyboard.press('ControlOrMeta+S');
  await expect(page.getByTestId('a11y-live-assertive')).toContainText('Save failed:', { timeout: 10_000 });
  scenarios['9_notifications'] = {
    polite: savedPolite,
    assertive: await text(page.getByTestId('a11y-live-assertive')),
    errorToast: await snap(page.locator('.toast-item.error').first()),
  };
  await page.unroute('**/api/project/save');

  // 10. Locale switch to zh-CN: names and descriptions follow.
  await page.locator('.lang-switch').selectOption('zh-CN');
  await expect(page.locator('html')).toHaveAttribute('lang', 'zh-CN');
  scenarios['10_locale_zh'] = {
    titleBar: await snap(page.locator('.title-bar')),
    viewportDescription: await text(page.locator('#viewport-description')),
    livePolite: await text(page.getByTestId('a11y-live-polite')),
  };

  try {
    writeFileSync('/tmp/opencode/a11y-snapshots.json', JSON.stringify(out, null, 2));
  } catch { /* non-fatal */ }
});
