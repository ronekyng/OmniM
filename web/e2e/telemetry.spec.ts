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
  await page.getByRole('button', { name: /Open sample project/ }).click();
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

test('buffered events never carry forbidden payload fields', async ({ page }) => {
  await page.goto('/projects');
  await page.getByRole('button', { name: /Open sample project/ }).click();
  await expect(page.locator('.title-bar')).toBeVisible({ timeout: 20_000 });
  // Trigger a save event.
  await page.keyboard.press('ControlOrMeta+S');
  await page.waitForTimeout(800);

  const payload = await page.evaluate(() => localStorage.getItem('omnim.telemetry.buffer') ?? '[]');
  const events = JSON.parse(payload) as Array<{ event: string; props: Record<string, unknown> }>;
  expect(events.some((e) => e.event === 'omnim.project.save')).toBe(true);
  for (const event of events) {
    expect(Object.keys(event).sort()).toEqual(['app_version', 'at', 'build_hash', 'event', 'props', 'schema_version']);
    for (const key of Object.keys(event.props)) {
      expect(['name', 'path', 'geometry', 'user', 'text']).not.toContain(key);
    }
  }
  expect(payload).not.toContain('Ground Floor');
});
