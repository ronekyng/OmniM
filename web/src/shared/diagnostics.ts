/**
 * FEEDBACK_ERRORS §9 (UI-FBK-10 / UI-TLM-05): the diagnostics bundle is a
 * single `.zip` with `manifest.json`, `logs.txt`, `commands.json` and
 * `environment.json`. It never carries geometry, object data or user object
 * names — only the project name and unit system.
 */

import { detectGpuCapabilities } from './gpuCapabilities';

const MAX_LOGS = 500;
const MAX_COMMANDS = 100;

type LogLine = { at: string; level: string; text: string };
type CommandRecord = { id: string; at: string; result: 'ok' | 'error' };

const logs: LogLine[] = [];
const commands: CommandRecord[] = [];

function pushLog(level: string, args: unknown[]): void {
  const text = args
    .map((a) => {
      if (typeof a === 'string') return a;
      if (a instanceof Error) return `${a.name}: ${a.message}`;
      try {
        return JSON.stringify(a);
      } catch {
        return String(a);
      }
    })
    .join(' ');
  logs.push({ at: new Date().toISOString(), level, text });
  if (logs.length > MAX_LOGS) logs.splice(0, logs.length - MAX_LOGS);
}

let installed = false;

/** Install console + window error capture once (called from `main.tsx`). */
export function installLogCapture(): void {
  if (installed || typeof window === 'undefined') return;
  installed = true;
  for (const level of ['log', 'info', 'warn', 'error'] as const) {
    const original = console[level].bind(console);
    console[level] = (...args: unknown[]) => {
      pushLog(level, args);
      original(...args);
    };
  }
  window.addEventListener('error', (event) => {
    pushLog('error', [event.message || 'window error']);
  });
  window.addEventListener('unhandledrejection', (event) => {
    pushLog('error', [`unhandled rejection: ${String(event.reason)}`]);
  });
  pushLog('info', [`app boot ${APP_VERSION} (${BUILD_HASH}) at ${location.pathname}`]);
}

/** Single recording point: every registry command run funnels through here. */
export function recordCommand(id: string, result: 'ok' | 'error'): void {
  commands.push({ id, at: new Date().toISOString(), result });
  if (commands.length > MAX_COMMANDS) commands.splice(0, commands.length - MAX_COMMANDS);
}

/** TELEMETRY §6: reduce filesystem paths to `<root>/…` before export. */
export function sanitizeText(text: string): string {
  return text
    .replace(/[A-Za-z]:\\[^\s"'<>]+/g, '<root>/…')
    .replace(/(^|[\s"'(])\/(?:[\w.-]+\/)+[\w.-]+/g, '$1<root>/…');
}

export function recentLogs(): LogLine[] {
  return [...logs];
}

export function recentCommands(): CommandRecord[] {
  return [...commands];
}

// ── Minimal ZIP (STORE, no compression) ──────────────────────────────────────
// A dependency-free writer keeps the bundle format exactly as the contract
// states without pulling a zip library into the client bundle.

const CRC_TABLE = (() => {
  const table = new Uint32Array(256);
  for (let n = 0; n < 256; n += 1) {
    let c = n;
    for (let k = 0; k < 8; k += 1) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    table[n] = c >>> 0;
  }
  return table;
})();

function crc32(bytes: Uint8Array): number {
  let crc = 0xffffffff;
  for (let i = 0; i < bytes.length; i += 1) crc = CRC_TABLE[(crc ^ bytes[i]) & 0xff] ^ (crc >>> 8);
  return (crc ^ 0xffffffff) >>> 0;
}

type ZipEntry = { name: string; data: Uint8Array };

function dosDateTime(date: Date): { time: number; date: number } {
  const time = (date.getHours() << 11) | (date.getMinutes() << 5) | Math.floor(date.getSeconds() / 2);
  const d = ((date.getFullYear() - 1980) << 9) | ((date.getMonth() + 1) << 5) | date.getDate();
  return { time, date: d };
}

export function buildZip(entries: ZipEntry[], when = new Date()): Uint8Array {
  const encoder = new TextEncoder();
  const { time, date } = dosDateTime(when);
  const locals: Uint8Array[] = [];
  const centrals: Uint8Array[] = [];
  let offset = 0;

  for (const entry of entries) {
    const name = encoder.encode(entry.name);
    const crc = crc32(entry.data);
    const local = new Uint8Array(30 + name.length + entry.data.length);
    const lv = new DataView(local.buffer);
    lv.setUint32(0, 0x04034b50, true);
    lv.setUint16(4, 20, true); // version needed
    lv.setUint16(6, 0x0800, true); // UTF-8 names
    lv.setUint16(8, 0, true); // STORE
    lv.setUint16(10, time, true);
    lv.setUint16(12, date, true);
    lv.setUint32(14, crc, true);
    lv.setUint32(18, entry.data.length, true);
    lv.setUint32(22, entry.data.length, true);
    lv.setUint16(26, name.length, true);
    lv.setUint16(28, 0, true);
    local.set(name, 30);
    local.set(entry.data, 30 + name.length);
    locals.push(local);

    const central = new Uint8Array(46 + name.length);
    const cv = new DataView(central.buffer);
    cv.setUint32(0, 0x02014b50, true);
    cv.setUint16(4, 20, true);
    cv.setUint16(6, 20, true);
    cv.setUint16(8, 0x0800, true);
    cv.setUint16(10, 0, true);
    cv.setUint16(12, time, true);
    cv.setUint16(14, date, true);
    cv.setUint32(16, crc, true);
    cv.setUint32(20, entry.data.length, true);
    cv.setUint32(24, entry.data.length, true);
    cv.setUint16(28, name.length, true);
    cv.setUint32(42, offset, true);
    central.set(name, 46);
    centrals.push(central);

    offset += local.length;
  }

  const centralSize = centrals.reduce((n, c) => n + c.length, 0);
  const eocd = new Uint8Array(22);
  const ev = new DataView(eocd.buffer);
  ev.setUint32(0, 0x06054b50, true);
  ev.setUint16(8, entries.length, true);
  ev.setUint16(10, entries.length, true);
  ev.setUint32(12, centralSize, true);
  ev.setUint32(16, offset, true);

  const total = offset + centralSize + eocd.length;
  const out = new Uint8Array(total);
  let pos = 0;
  for (const part of [...locals, ...centrals, eocd]) {
    out.set(part, pos);
    pos += part.length;
  }
  return out;
}

// ── Bundle assembly ─────────────────────────────────────────────────────────

export const APP_VERSION: string =
  typeof __APP_VERSION__ !== 'undefined' ? __APP_VERSION__ : 'dev';
export const BUILD_HASH: string =
  typeof __BUILD_HASH__ !== 'undefined' ? __BUILD_HASH__ : 'dev';

export type DiagnosticsBundle = {
  blob: Blob;
  files: string[];
  manifest: Record<string, unknown>;
};

async function fetchJson(path: string): Promise<Record<string, unknown> | null> {
  try {
    const res = await fetch(path);
    if (!res.ok) return null;
    return (await res.json()) as Record<string, unknown>;
  } catch {
    return null;
  }
}

export async function buildDiagnosticsBundle(): Promise<DiagnosticsBundle> {
  pushLog('info', ['diagnostics bundle requested']);
  const encoder = new TextEncoder();
  const gpu = detectGpuCapabilities();
  const [server, projectMeta, project] = await Promise.all([
    fetchJson('/api/diagnostics'),
    fetchJson('/api/project/meta'),
    fetchJson('/api/project'),
  ]);

  const meta = (projectMeta ?? {}) as { name?: string; unit_system?: string };
  const projectData = (project ?? {}) as { name?: string; units?: string };
  const projectInfo = {
    name: meta.name ?? projectData.name ?? 'unknown',
    unit_system: meta.unit_system ?? projectData.units ?? 'unknown',
  };

  const environment = {
    appVersion: APP_VERSION,
    buildHash: BUILD_HASH,
    userAgent: navigator.userAgent,
    locale: navigator.language,
    theme: document.documentElement.dataset.theme ?? null,
    gpu,
    screen: { width: window.screen.width, height: window.screen.height },
    server: server
      ? {
          version: server.server_version,
          routesHash: server.routes_hash,
          routeCount: server.route_count,
        }
      : null,
  };

  const manifest = {
    generatedAt: new Date().toISOString(),
    appVersion: APP_VERSION,
    buildHash: BUILD_HASH,
    server: environment.server,
    project: projectInfo,
    files: ['manifest.json', 'logs.txt', 'commands.json', 'environment.json'],
  };

  const logsText = recentLogs()
    .map((line) => `${line.at} [${line.level}] ${sanitizeText(line.text)}`)
    .join('\n');
  const commandsJson = JSON.stringify(recentCommands(), null, 2);

  const zip = buildZip([
    { name: 'manifest.json', data: encoder.encode(JSON.stringify(manifest, null, 2)) },
    { name: 'logs.txt', data: encoder.encode(logsText) },
    { name: 'commands.json', data: encoder.encode(commandsJson) },
    { name: 'environment.json', data: encoder.encode(JSON.stringify(environment, null, 2)) },
  ]);

  return {
    blob: new Blob([zip.buffer as ArrayBuffer], { type: 'application/zip' }),
    files: manifest.files,
    manifest,
  };
}

export async function downloadDiagnostics(): Promise<void> {
  const { blob } = await buildDiagnosticsBundle();
  // TELEMETRY §2: diagnostics export is a product event (user trigger only).
  const { recordEvent } = await import('./telemetry');
  recordEvent('omnim.diagnostics.export', { trigger: 'user' });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = 'omnim-diagnostics.zip';
  a.click();
  URL.revokeObjectURL(url);
}
