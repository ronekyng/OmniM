import { expect, test } from '@playwright/test';
import { readFileSync } from 'node:fs';

/** FEEDBACK_ERRORS §9 (UI-FBK-10 / UI-TLM-05): the diagnostics export is a
 *  single ZIP with manifest.json, logs.txt, commands.json and environment.json.
 *  It carries capability/log/command data and project name+units only — never
 *  geometry or user object names. */

function unzip(bytes: Buffer): Record<string, string> {
  const out: Record<string, string> = {};
  let offset = 0;
  while (offset + 4 <= bytes.length && bytes.readUInt32LE(offset) === 0x04034b50) {
    const size = bytes.readUInt32LE(offset + 18);
    const nameLen = bytes.readUInt16LE(offset + 26);
    const extraLen = bytes.readUInt16LE(offset + 28);
    const name = bytes.subarray(offset + 30, offset + 30 + nameLen).toString('utf-8');
    const dataStart = offset + 30 + nameLen + extraLen;
    out[name] = bytes.subarray(dataStart, dataStart + size).toString('utf-8');
    offset = dataStart + size;
  }
  return out;
}

test.use({ locale: 'en-US' });

test('export diagnostics bundle ships the four contract files', async ({ page }) => {
  await page.goto('/projects');
  await page.getByRole('button', { name: /Open sample project/ }).click();
  await expect(page.locator('.title-bar')).toBeVisible({ timeout: 20_000 });

  // Run a registry command first so commands.json has history.
  await page.keyboard.press('ControlOrMeta+K');
  await page.keyboard.type('describe scene');
  await page.keyboard.press('Enter');
  await page.waitForTimeout(300);

  const downloadPromise = page.waitForEvent('download');
  await page.keyboard.press('ControlOrMeta+K');
  await page.keyboard.type('Export diagnostics bundle');
  await page.keyboard.press('Enter');
  const download = await downloadPromise;
  expect(download.suggestedFilename()).toBe('omnim-diagnostics.zip');

  const path = await download.path();
  expect(path).toBeTruthy();
  const files = unzip(readFileSync(path as string));

  expect(Object.keys(files).sort()).toEqual(
    ['commands.json', 'environment.json', 'logs.txt', 'manifest.json'].sort(),
  );

  const manifest = JSON.parse(files['manifest.json']) as {
    appVersion: string;
    buildHash: string;
    server: { version: string; routesHash: string; routeCount: number } | null;
    project: { name: string; unit_system: string };
    files: string[];
  };
  expect(manifest.appVersion).toBeTruthy();
  expect(manifest.buildHash).toBeTruthy();
  // Server version + route-table hash (UI-FBK-10 table).
  expect(manifest.server).not.toBeNull();
  expect(manifest.server?.version).toBeTruthy();
  expect(manifest.server?.routesHash).toMatch(/^[0-9a-f]{16}$/);
  expect(manifest.server?.routeCount ?? 0).toBeGreaterThan(10);
  // Project meta: name + unit system only.
  expect(manifest.project.unit_system).toBeTruthy();
  expect(manifest.files).toEqual(['manifest.json', 'logs.txt', 'commands.json', 'environment.json']);

  const environment = JSON.parse(files['environment.json']) as {
    userAgent: string;
    gpu: { webgl2: boolean; renderer: string };
    locale: string;
  };
  expect(environment.userAgent).toContain('Mozilla');
  expect(environment.gpu.webgl2).toBe(true);
  expect(environment.gpu.renderer.length).toBeGreaterThan(0);

  const commands = JSON.parse(files['commands.json']) as { id: string; at: string; result: string }[];
  expect(commands.length).toBeGreaterThan(0);
  expect(commands.some((c) => c.id === 'view.describeScene')).toBe(true);
  for (const command of commands) {
    expect(command).not.toHaveProperty('geometry');
    expect(command).not.toHaveProperty('params');
  }

  expect(files['logs.txt'].length).toBeGreaterThan(0);
  // Privacy: no object names or geometry in any file. The sample project's
  // object names must never leak into the bundle.
  const all = Object.values(files).join('\n');
  expect(all).not.toContain('Ground Floor');
  expect(all).not.toContain('vertices');
  expect(all).not.toContain('"geometry"');

  // TELEMETRY §6 trigger: the help surface also exports diagnostics.
  await page.keyboard.press('F1');
  const help = page.getByRole('dialog', { name: /Keyboard shortcuts/i });
  await expect(help.getByRole('button', { name: 'Export diagnostics bundle' })).toBeVisible();
  await page.keyboard.press('Escape');
});
