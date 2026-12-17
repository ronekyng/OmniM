import { expect, test } from '@playwright/test';

/** SECURITY_PRIVACY §6 (UI-SEC-05) + TELEMETRY §1/§2: telemetry is off by
 *  default, consent is explicit/revocable in plain language, refusal discards
 *  the local buffer, and no telemetry network calls exist in this release. */

test.use({ locale: 'en-US' });

test('telemetry is off by default and no telemetry request leaves the app', async ({ page }) => {
  const telemetryRequests: string[] = [];
  page.on('request', (req) => {
    const url = req.url();
    // Ignore the app's own origin (module graph + API proxy); only external
    // telemetry would count as a violation.
    if (!url.startsWith('http://127.0.0.1:5174')) {
      if (/telemetry|analytics|collect|sentry|segment/i.test(url)) telemetryRequests.push(url);
    }
  });

  await page.goto('/projects');
  await page.locator('.sample-button').click();
  await expect(page.locator('.title-bar')).toBeVisible({ timeout: 20_000 });

  // Consent defaults to undecided (off) and app events stay local.
  expect(await page.evaluate(() => localStorage.getItem('omnim.telemetry.consent'))).toBeNull();
  const buffer = await page.evaluate(() => {
    const raw = localStorage.getItem('omnim.telemetry.buffer');
    return raw ? (JSON.parse(raw) as unknown[]) : [];
  });
  expect(buffer.length).toBeGreaterThan(0);

  // The settings dialog explains the policy in plain language.
  await page.getByRole('button', { name: 'Settings & about' }).click();
  const dialog = page.getByRole('dialog', { name: 'Settings' });
  await expect(dialog).toContainText('Off by default');
  await expect(dialog).toContainText('never geometry, object names, file paths');

  // Explicit opt-in is stored.
  await dialog.getByRole('combobox', { name: 'Product telemetry' }).selectOption('granted');
  expect(await page.evaluate(() => localStorage.getItem('omnim.telemetry.consent'))).toBe('granted');

  // Revocation is allowed and discards the buffer.
  await dialog.getByRole('combobox', { name: 'Product telemetry' }).selectOption('denied');
  expect(await page.evaluate(() => localStorage.getItem('omnim.telemetry.consent'))).toBe('denied');
  expect(await page.evaluate(() => localStorage.getItem('omnim.telemetry.buffer'))).toBeNull();

  expect(telemetryRequests).toEqual([]);
});

test('funnel events record in order with a per-session id', async ({ page }) => {
  await page.goto('/projects');
  await page.locator('.sample-button').click();
  await expect(page.locator('.title-bar')).toBeVisible({ timeout: 20_000 });

  // Create a storey through the registry + form (object.create step).
  await page.keyboard.press('ControlOrMeta+K');
  await page.getByRole('combobox').fill('Create storey');
  await page.keyboard.press('Enter');
  const createPanel = page.locator('.create-panel');
  await expect(createPanel).toBeVisible({ timeout: 10_000 });
  await createPanel.locator('button.primary').click();
  await expect(page.locator('.toast-container')).toContainText(/Created|已创建/, { timeout: 15_000 });
  // Explicit save (project.save step).
  await page.keyboard.press('ControlOrMeta+S');
  await page.waitForTimeout(800);

  const events = await page.evaluate(() => {
    const raw = localStorage.getItem('omnim.telemetry.buffer');
    return (raw ? JSON.parse(raw) : []) as Array<{ event: string; session_id: string }>;
  });
  const names = events.map((e) => e.event);
  for (const step of ['omnim.app.start', 'omnim.project.create', 'omnim.object.create', 'omnim.project.save']) {
    expect(names).toContain(step);
  }
  const ids = new Set(events.map((e) => e.session_id));
  expect(ids.size).toBe(1);
});

test('a session drop records a coded blocking error without model content', async ({ page, context }) => {
  await page.goto('/projects');
  await page.locator('.sample-button').click();
  await expect(page.locator('.title-bar')).toBeVisible({ timeout: 20_000 });

  await context.setOffline(true);
  await expect(page.getByTestId('offline-banner')).toBeVisible({ timeout: 15_000 });

  const events = await page.evaluate(() => {
    const raw = localStorage.getItem('omnim.telemetry.buffer');
    return (raw ? JSON.parse(raw) : []) as Array<{ event: string; props: Record<string, unknown> }>;
  });
  const error = events.find((e) => e.event === 'omnim.error.shown');
  expect(error).toBeTruthy();
  expect(error!.props.code).toBe('OMNI-NET-0001');
  expect(Object.keys(error!.props).sort()).toEqual([
    'area', 'code', 'correlation_id', 'operation', 'result', 'severity',
  ]);
  expect(JSON.stringify(error)).not.toContain('Sample Project');
  await context.setOffline(false);
});

test('buffered events never carry forbidden payload fields', async ({ page }) => {
  await page.goto('/projects');
  await page.locator('.sample-button').click();
  await expect(page.locator('.title-bar')).toBeVisible({ timeout: 20_000 });
  // Trigger a save event.
  await page.keyboard.press('ControlOrMeta+S');
  await page.waitForTimeout(800);

  const payload = await page.evaluate(() => localStorage.getItem('omnim.telemetry.buffer') ?? '[]');
  const events = JSON.parse(payload) as Array<{ event: string; props: Record<string, unknown> }>;
  expect(events.some((e) => e.event === 'omnim.project.save')).toBe(true);
  for (const event of events) {
    expect(Object.keys(event).sort()).toEqual(['app_version', 'at', 'build_hash', 'event', 'props', 'schema_version', 'session_id']);
    for (const key of Object.keys(event.props)) {
      expect(['name', 'path', 'geometry', 'user', 'text']).not.toContain(key);
    }
  }
  expect(payload).not.toContain('Ground Floor');
});
