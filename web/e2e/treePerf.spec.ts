import { writeFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';

/** PERFORMANCE §7 (UI-PRF-07): the object tree virtualizes 5000 nodes — only a
 *  window of rows is mounted, scrolling to the end reaches the last node, and
 *  a continuous sweep sustains ≥50 fps. */
test.use({ locale: 'en-US' });

const API = 'http://127.0.0.1:3100';
const ROW_HEIGHT = 48;

test('5000-node tree virtualizes and scrolls at 50+ fps', async ({ page }) => {
  test.setTimeout(120_000);
  const created = await page.request.post(`${API}/api/project/new`, {
    data: { name: `Tree Perf Fixture ${Date.now()}`, sample: true },
  });
  expect(created.ok()).toBeTruthy();

  const current = (await (await page.request.get(`${API}/api/project/current`)).json()) as {
    path: string;
  };
  const project = (await (await page.request.get(`${API}/api/project`)).json()) as {
    objects: { objects: Record<string, Record<string, unknown>> };
  };
  const template = Object.values(project.objects.objects)[0];
  const objects: Record<string, Record<string, unknown>> = {};
  objects['tree-root'] = {
    ...template,
    id: 'tree-root',
    name: 'Tree Root',
    parent_id: null,
  };
  for (let i = 1; i < 5000; i += 1) {
    objects[`tree-node-${i}`] = {
      ...template,
      id: `tree-node-${i}`,
      name: `Node ${String(i).padStart(4, '0')}`,
      parent_id: 'tree-root',
    };
  }
  project.objects.objects = objects;
  writeFileSync(current.path, JSON.stringify(project));

  const opened = await page.request.post(`${API}/api/project/open`, { data: { path: current.path } });
  expect(opened.ok()).toBeTruthy();

  await page.goto('/');
  await expect(page.locator('.title-bar')).toBeVisible({ timeout: 20_000 });
  const tree = page.getByRole('tree', { name: /Object tree|对象树/ });
  await expect(tree).toBeVisible({ timeout: 20_000 });

  // Only a window of rows is mounted for 5000 logical nodes.
  const rendered = await page.locator('.tree-node').count();
  expect(rendered).toBeGreaterThan(5);
  expect(rendered).toBeLessThan(200);

  const scroll = page.locator('.object-tree-scroll');
  const metrics = await scroll.evaluate((el) => ({
    scrollHeight: el.scrollHeight,
    clientHeight: el.clientHeight,
  }));
  expect(metrics.scrollHeight).toBeGreaterThanOrEqual(5000 * ROW_HEIGHT);

  // The far end of the list renders on demand.
  await scroll.evaluate((el) => {
    el.scrollTop = el.scrollHeight;
  });
  const lastRow = page.locator('.tree-node[data-row-index="4999"]');
  await expect(lastRow).toBeVisible({ timeout: 10_000 });
  await expect(lastRow).toHaveAttribute('aria-posinset', '5000');

  // Settle initial workspace work (same long-task method as perf.spec.ts) so
  // the sweep measures scrolling rather than project-open tail work.
  await page.evaluate(
    () =>
      new Promise<void>((resolve) => {
        let lastLong = performance.now();
        const observer = new PerformanceObserver((list) => {
          for (const entry of list.getEntries()) {
            if (entry.duration > 30) lastLong = performance.now();
          }
        });
        observer.observe({ entryTypes: ['longtask'] });
        const settled = () => {
          observer.disconnect();
          resolve();
        };
        const check = () => {
          if (performance.now() - lastLong > 500) settled();
          else setTimeout(check, 120);
        };
        setTimeout(check, 400);
        setTimeout(settled, 8_000);
      }),
  );
  // Warm the begin-frame clock with a continuous rAF loop before sampling
  // (headless Chromium ramps rAF cadence after ~2 s of active frames).
  await page.evaluate(
    () =>
      new Promise<void>((resolve) => {
        const start = performance.now();
        const tick = (now: number) => {
          if (now - start < 2500) requestAnimationFrame(tick);
          else resolve();
        };
        requestAnimationFrame(tick);
      }),
  );
  // Continuous wheel-speed sweep (12,000 px/s — about 20 viewport heights
  // per second) for 2 s, counting animation frames.
  const fps = await page.evaluate(
    () =>
      new Promise<number>((resolve) => {
        const el = document.querySelector('.object-tree-scroll') as HTMLElement;
        const duration = 2000;
        const speed = 12000;
        const start = performance.now();
        let frames = 0;
        const tick = (now: number) => {
          frames += 1;
          const elapsed = Math.min(duration, now - start);
          el.scrollTop = Math.min(
            el.scrollHeight - el.clientHeight,
            (elapsed / 1000) * speed,
          );
          if (elapsed < duration) requestAnimationFrame(tick);
          else resolve((frames * 1000) / (now - start));
        };
        requestAnimationFrame(tick);
      }),
  );
  console.log(
    '[tree-perf]',
    JSON.stringify({
      rendered,
      scrollHeight: metrics.scrollHeight,
      clientHeight: metrics.clientHeight,
      fps,
    }),
  );
  expect(fps).toBeGreaterThanOrEqual(50);
});
