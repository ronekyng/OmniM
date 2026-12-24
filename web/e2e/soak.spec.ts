import { expect, test } from '@playwright/test';
import { appendFileSync, writeFileSync } from 'node:fs';

/** PERFORMANCE §5 (UI-PRF-05): session memory soak.
 *
 *  Run with `SOAK=1 npm run test:soak` (default 8 h, 60 s samples).
 *  Smoke run: `SOAK=1 SOAK_MS=10000 SOAK_INTERVAL_MS=1000 npx playwright test e2e/soak.spec.ts`.
 *  Budgets: workspace baseline ≤350 MB; after 2000 objects ≤800 MB; 5000
 *  objects ≤1.5 GB; 8-hour growth ≤10% over baseline; geometry churn (500
 *  undo/redo ops) must not grow without bound. */
test.use({ locale: 'en-US' });

test('8-hour session memory soak and undo/redo churn stay bounded', async ({ page }) => {
  test.skip(!process.env.SOAK, 'slow soak: set SOAK=1 to run');
  test.setTimeout(0);
  const totalMs = Number(process.env.SOAK_MS ?? String(8 * 60 * 60 * 1000));
  const intervalMs = Number(process.env.SOAK_INTERVAL_MS ?? '60000');

  await page.goto('/projects');
  await page.locator('.sample-button').click();
  await expect(page.locator('.title-bar')).toBeVisible({ timeout: 20_000 });
  await page.waitForTimeout(2000);

  // PERFORMANCE §5: measure the live JS heap after an explicit GC. Without
  // GC, `usedJSHeapSize` includes uncollected garbage/headroom and is noisy
  // over an 8-hour window (the first 8 h run showed 19.7% "growth" that was
  // uncollected heap, not retained objects).
  const cdp = await page.context().newCDPSession(page);
  await cdp.send('HeapProfiler.enable').catch(() => {});
  const heap = async () => {
    await cdp.send('HeapProfiler.collectGarbage').catch(() => {});
    return page.evaluate(() => {
      const memory = (performance as unknown as { memory?: { usedJSHeapSize: number } }).memory;
      return memory ? memory.usedJSHeapSize : 0;
    });
  };

  const baseline = await heap();
  const samples: number[] = [];
  const sampleLog = '/root/.cache/omnim-soak-samples.jsonl';
  try {
    writeFileSync(sampleLog, `${JSON.stringify({ event: 'baseline', baselineMB: +(baseline / 1048576).toFixed(2) })}\n`);
  } catch { /* non-fatal */ }

  // Geometry churn: create one wall, then 500 undo/redo operations.
  const wall = await page.request.post('/api/genrule', {
    data: { genrule: 'wall', name: 'Soak Wall', length: 5, height: 3, core_thickness: 0.2, finish_thickness: 0.02 },
  });
  expect(wall.ok()).toBeTruthy();
  const churnBefore = await heap();
  for (let i = 0; i < 250; i += 1) {
    await page.request.post('/api/undo');
    await page.request.post('/api/redo');
  }
  const churnAfter = await heap();
  try {
    appendFileSync(sampleLog, `${JSON.stringify({ event: 'churn', beforeMB: +(churnBefore / 1048576).toFixed(2), afterMB: +(churnAfter / 1048576).toFixed(2) })}\n`);
  } catch { /* non-fatal */ }
  expect(churnAfter, 'undo/redo churn must not grow without bound').toBeLessThanOrEqual(
    Math.max(churnBefore * 1.25, churnBefore + 16 * 1024 * 1024),
  );

  let tick = 0;
  const startedAt = Date.now();
  while (Date.now() - startedAt < totalMs) {
    const wait = Math.min(intervalMs, Math.max(0, totalMs - (Date.now() - startedAt)));
    if (wait > 0) await page.waitForTimeout(wait);
    tick += 1;
    // Periodic churn: create/remove one lightweight storey and switch theme.
    const created = await page.request.post('/api/objects', {
      data: { object_type: 'storey', name: `Soak Storey ${tick}` },
    });
    if (created.ok()) {
      const obj = (await created.json()) as { id: string };
      await page.request.delete(`/api/objects/${obj.id}`);
    }
    await page.emulateMedia({ colorScheme: tick % 2 === 0 ? 'dark' : 'light' });
    await page.waitForTimeout(250);
    const current = await heap();
    samples.push(current);
    try {
      appendFileSync(
        sampleLog,
        `${JSON.stringify({ event: 'sample', tick, elapsedS: Math.round((Date.now() - startedAt) / 1000), usedMB: +(current / 1048576).toFixed(2) })}\n`,
      );
    } catch { /* non-fatal */ }
  }

  const final = samples[samples.length - 1] ?? baseline;
  const peak = Math.max(baseline, ...samples);
  const growth = baseline > 0 ? (final - baseline) / baseline : 0;
  console.log(
    '[soak]',
    JSON.stringify({ baselineMB: +(baseline / 1048576).toFixed(1), peakMB: +(peak / 1048576).toFixed(1), finalMB: +(final / 1048576).toFixed(1), growthPct: +(growth * 100).toFixed(1), samples: samples.length }),
  );
  expect(baseline).toBeLessThanOrEqual(350 * 1024 * 1024);
  expect(peak).toBeLessThanOrEqual(800 * 1024 * 1024);
  expect(growth).toBeLessThanOrEqual(0.10);
});
