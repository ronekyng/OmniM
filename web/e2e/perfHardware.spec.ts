import { test as base, expect, chromium, type Page } from '@playwright/test';

/** PERFORMANCE §4.1 (UI-PRF-03): hardware-GPU frame-rate scenarios.
 *
 *  Optional fixture — set `WIN_CDP` to a CDP endpoint of a hardware-GPU
 *  Chromium/Chrome (e.g. Windows Chrome launched with
 *  `--remote-debugging-port=9222`) and run with `playwright.hardware.config.ts`
 *  against the local dev servers (API 3100 / web 5174). CI Chromium has no
 *  hardware GPU, so the test skips when `WIN_CDP` is unset.
 *
 *  Scenarios (budgets from PERFORMANCE §4.1):
 *   500 parts orbit ≥45 fps; 2000 parts orbit ≥30 fps;
 *   2000 parts static ≥30 fps; 5000 parts static (storey filter) ≥20 fps. */

const API = process.env.WIN_API_URL ?? 'http://127.0.0.1:3100';
const WEB = process.env.WIN_WEB_URL ?? 'http://127.0.0.1:5174';

const test = base.extend<{ page: Page }>({
  page: async ({}, use, testInfo) => {
    if (!process.env.WIN_CDP) {
      testInfo.skip(true, 'hardware perf: set WIN_CDP to a CDP-enabled hardware-GPU browser');
      return;
    }
    const browser = await chromium.connectOverCDP(process.env.WIN_CDP);
    const context = browser.contexts()[0] ?? (await browser.newContext());
    const page = await context.newPage();
    await page.bringToFront();
    await use(page);
    await page.close().catch(() => {});
  },
});

async function settle(page: Page) {
  await page.evaluate(
    () =>
      new Promise<void>((resolve) => {
        let lastLong = performance.now();
        const observer = new PerformanceObserver((list) => {
          for (const entry of list.getEntries()) if (entry.duration > 30) lastLong = performance.now();
        });
        try {
          observer.observe({ entryTypes: ['longtask'] });
        } catch {
          /* unsupported */
        }
        const check = () => {
          if (performance.now() - lastLong > 700) {
            observer.disconnect();
            resolve();
          } else {
            setTimeout(check, 150);
          }
        };
        setTimeout(check, 500);
        setTimeout(() => {
          observer.disconnect();
          resolve();
        }, 30_000);
      }),
  );
  await page.waitForTimeout(500);
}

async function buildProject(page: Page, name: string, partsTarget: number, withStorey: boolean) {
  const created = await page.request.post(`${API}/api/project/new`, {
    data: { name: `${name}-${Date.now()}`, sample: false },
  });
  expect(created.ok()).toBeTruthy();
  let parentId: string | undefined;
  if (withStorey) {
    const storey = await page.request.post(`${API}/api/objects`, {
      data: { object_type: 'storey', name: 'Floor 0' },
    });
    parentId = ((await storey.json()) as { id: string }).id;
  }
  let left = partsTarget;
  let assembly = 0;
  while (left > 0) {
    const count = Math.min(64, left);
    const parts = Array.from({ length: count }, (_, i) => {
      const k = assembly * 64 + i;
      return {
        name: `P${assembly}-${i}`,
        shape: 'box',
        p1: 0.15,
        p2: 0.15,
        p3: 0.15,
        position: { x: (k % 45) * 0.25 - 5.5, y: (Math.floor(k / 45) % 45) * 0.25 - 5.5, z: 0 },
      };
    });
    const res = await page.request.post(`${API}/api/assemblies`, {
      data: { name: `A${assembly}`, parent_id: parentId, skip_series_gate: true, parts },
    });
    expect(res.ok(), await res.text()).toBeTruthy();
    left -= count;
    assembly += 1;
  }
  await page.goto(`${WEB}/`);
  await expect(page.locator('.title-bar')).toBeVisible({ timeout: 30_000 });
  await expect(page.getByRole('application', { name: /3D viewport|3D 视口/ })).toBeVisible({
    timeout: 30_000,
  });
  await page.bringToFront();
  await settle(page);
  return parentId;
}

async function idleFps(page: Page, ms = 2000) {
  await page.bringToFront();
  await page.mouse.move(300, 300);
  await page.waitForTimeout(300);
  return page.evaluate(
    (duration) =>
      new Promise<number>((resolve) => {
        let frames = 0;
        const start = performance.now();
        const tick = (now: number) => {
          frames += 1;
          if (now - start < duration) requestAnimationFrame(tick);
          else resolve((frames * 1000) / (now - start));
        };
        requestAnimationFrame(tick);
      }),
    ms,
  );
}

async function orbitFps(page: Page, ms = 3000) {
  const canvas = page.locator('.viewer-content canvas').first();
  const box = await canvas.boundingBox();
  expect(box).not.toBeNull();
  const cx = box!.x + box!.width / 2;
  const cy = box!.y + box!.height / 2;
  await page.mouse.move(cx, cy);
  await page.mouse.down({ button: 'right' });
  const measure = page.evaluate(
    (duration) =>
      new Promise<{ fps: number; maxMs: number }>((resolve) => {
        let frames = 0;
        let maxMs = 0;
        let last = performance.now();
        const start = last;
        const tick = (now: number) => {
          frames += 1;
          maxMs = Math.max(maxMs, now - last);
          last = now;
          if (now - start < duration) requestAnimationFrame(tick);
          else resolve({ fps: (frames * 1000) / (now - start), maxMs });
        };
        requestAnimationFrame(tick);
      }),
    ms,
  );
  const start = Date.now();
  let step = 0;
  while (Date.now() - start < ms) {
    step += 1;
    await page.mouse.move(cx + Math.sin(step / 8) * 120, cy + Math.cos(step / 11) * 60);
    await page.waitForTimeout(12);
  }
  await page.mouse.up({ button: 'right' });
  return measure;
}

test('hardware-GPU frame-rate budgets (500/2000/5000 objects)', async ({ page }) => {
  test.setTimeout(600_000);
  const results: Record<string, unknown> = {};

  // 500 objects orbit ≥45 fps.
  await buildProject(page, 'WinPerf500', 500, false);
  const orbit500 = await orbitFps(page);
  results.orbit_500 = { fps: +orbit500.fps.toFixed(1), maxFrameMs: +orbit500.maxMs.toFixed(1) };
  expect(orbit500.fps).toBeGreaterThanOrEqual(45);

  // 2000 objects static ≥30 fps and orbit ≥30 fps.
  await buildProject(page, 'WinPerf2000', 2000, false);
  const static2000 = await idleFps(page);
  const orbit2000 = await orbitFps(page);
  results.static_2000 = { fps: +static2000.toFixed(1) };
  results.orbit_2000 = { fps: +orbit2000.fps.toFixed(1), maxFrameMs: +orbit2000.maxMs.toFixed(1) };
  expect(static2000).toBeGreaterThanOrEqual(30);
  expect(orbit2000.fps).toBeGreaterThanOrEqual(30);

  // 5000 objects static with the storey filter active ≥20 fps.
  const storeyId = await buildProject(page, 'WinPerf5000', 5000, true);
  if (storeyId) {
    await page.locator('.viewport-storey-control select').selectOption(storeyId);
    await page.waitForTimeout(1000);
  }
  const static5000 = await idleFps(page);
  results.static_5000_filtered = { fps: +static5000.toFixed(1) };
  expect(static5000).toBeGreaterThanOrEqual(20);

  console.log('[perf-hardware]', JSON.stringify(results));
});
