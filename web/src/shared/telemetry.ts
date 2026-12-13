/**
 * SECURITY_PRIVACY §6 (UI-SEC-05) + TELEMETRY §2 (UI-TLM-01): opt-in,
 * versioned product events. Default is off; before a decision events stay in a
 * local buffer and are discarded on refusal. The payload allowlist is the
 * privacy boundary: names, paths, geometry, usernames and free text can never
 * be recorded. This release ships no collector — granted events remain local
 * and can leave only through the user-triggered diagnostics bundle.
 */

import { APP_VERSION, BUILD_HASH } from './diagnostics';

export const EVENT_SCHEMA_VERSION = 1;

export type PropType = 'string' | 'number' | 'boolean';

type EventDefinition = {
  name: string;
  version: number;
  /** The only properties the event may carry (TELEMETRY §2 dictionary). */
  props: Record<string, PropType>;
};

/** Keep in lockstep with docs/specification/ui/TELEMETRY(.zh-CN).md §2 — the
 *  unit test reads the document and fails on drift. */
export const EVENT_DEFINITIONS: EventDefinition[] = [
  { name: 'omnim.app.start', version: 1, props: { app_version: 'string', locale: 'string', theme: 'string' } },
  { name: 'omnim.project.create', version: 1, props: { template_id: 'string', unit_system: 'string' } },
  { name: 'omnim.project.open', version: 1, props: { source: 'string', load_ms: 'number', object_count_bucket: 'string' } },
  { name: 'omnim.project.save', version: 1, props: { result: 'string', duration_ms: 'number', object_count_bucket: 'string' } },
  { name: 'omnim.project.recover', version: 1, props: { offered: 'boolean', accepted: 'boolean' } },
  { name: 'omnim.object.create', version: 1, props: { object_type: 'string', method: 'string' } },
  { name: 'omnim.object.delete', version: 1, props: { object_type: 'string', child_count_bucket: 'string' } },
  { name: 'omnim.selection.change', version: 1, props: { count_bucket: 'string', source: 'string' } },
  { name: 'omnim.panel.switch', version: 1, props: { dock: 'string', tab_id: 'string' } },
  { name: 'omnim.theme.change', version: 1, props: { from: 'string', to: 'string' } },
  { name: 'omnim.locale.change', version: 1, props: { from: 'string', to: 'string' } },
  { name: 'omnim.error.shown', version: 1, props: { code: 'string', severity: 'string', area: 'string', operation: 'string', result: 'string', correlation_id: 'string' } },
  { name: 'omnim.diagnostics.export', version: 1, props: { trigger: 'string' } },
];

export type TelemetryEventName = string;

export type TelemetryEvent = {
  event: TelemetryEventName;
  /** Random per browser session (sessionStorage, never persisted long-term). */
  session_id: string;
  schema_version: number;
  at: string;
  app_version: string;
  build_hash: string;
  props: Record<string, string | number | boolean>;
};

export type Consent = 'granted' | 'denied' | null;

const CONSENT_KEY = 'omnim.telemetry.consent';
const SESSION_KEY = 'omnim.telemetry.sid';
const BUFFER_KEY = 'omnim.telemetry.buffer';
const MAX_BUFFER = 200;

function sessionId(): string {
  try {
    const stored = sessionStorage.getItem(SESSION_KEY);
    if (stored) return stored;
    const id = crypto.randomUUID();
    sessionStorage.setItem(SESSION_KEY, id);
    return id;
  } catch {
    return crypto.randomUUID();
  }
}

let memoryBuffer: TelemetryEvent[] = [];
let loaded = false;

export function getConsent(): Consent {
  try {
    const raw = localStorage.getItem(CONSENT_KEY);
    return raw === 'granted' || raw === 'denied' ? raw : null;
  } catch {
    return null;
  }
}

export function setConsent(consent: Exclude<Consent, null>): void {
  try {
    localStorage.setItem(CONSENT_KEY, consent);
  } catch { /* private mode: session-only consent */ }
  if (consent === 'denied') {
    memoryBuffer = [];
    try {
      localStorage.removeItem(BUFFER_KEY);
    } catch { /* ignore */ }
  }
}

export function countBucket(n: number): string {
  if (n <= 0) return '0';
  if (n < 10) return '1-9';
  if (n < 100) return '10-99';
  if (n < 1000) return '100-999';
  return '1000+';
}

/** Strip free-text/path-like values: only short enum-ish tokens survive. */
function sanitizeValue(value: unknown): string | number | boolean | null {
  if (typeof value === 'number') return Number.isFinite(value) ? value : null;
  if (typeof value === 'boolean') return value;
  if (typeof value !== 'string') return null;
  if (value.length > 64) return null;
  if (/[\\/]/.test(value)) return null; // paths never leave
  if (/\s{2,}/.test(value)) return null; // free text never leaves
  return value;
}

function loadBuffer(): TelemetryEvent[] {
  if (loaded) return memoryBuffer;
  loaded = true;
  try {
    const raw = localStorage.getItem(BUFFER_KEY);
    if (raw) memoryBuffer = (JSON.parse(raw) as TelemetryEvent[]).slice(-MAX_BUFFER);
  } catch {
    memoryBuffer = [];
  }
  return memoryBuffer;
}

function persistBuffer(): void {
  if (getConsent() === 'denied') return;
  try {
    localStorage.setItem(BUFFER_KEY, JSON.stringify(memoryBuffer.slice(-MAX_BUFFER)));
  } catch { /* private mode: memory only */ }
}

/** Record one product event. Unknown events or unauthorised properties are
 *  dropped — the dictionary is the allowlist (TELEMETRY §2). */
export function recordEvent(name: TelemetryEventName, props: Record<string, unknown> = {}): TelemetryEvent | null {
  const definition = EVENT_DEFINITIONS.find((d) => d.name === name);
  if (!definition) return null;
  const clean: Record<string, string | number | boolean> = {};
  for (const [key, type] of Object.entries(definition.props)) {
    const value = sanitizeValue(props[key]);
    if (value === null) continue;
    if (typeof value !== type) continue;
    clean[key] = value;
  }
  const event: TelemetryEvent = {
    event: name,
    schema_version: definition.version,
    at: new Date().toISOString(),
    session_id: sessionId(),
    app_version: APP_VERSION,
    build_hash: BUILD_HASH,
    props: clean,
  };
  loadBuffer().push(event);
  if (memoryBuffer.length > MAX_BUFFER) memoryBuffer = memoryBuffer.slice(-MAX_BUFFER);
  persistBuffer();
  return event;
}

const ERROR_CODE_RE = /^OMNI-[A-Z]+-\d{4}$/;

/** TELEMETRY §4 (UI-TLM-03): record an error outcome. The payload carries the
 *  coded fields only — never model content or stacks. Sampling: blocking 100%,
 *  recoverable 25%, validation 0%. A correlation id is also written to the
 *  local diagnostics log so the bundle can be matched. */
export function recordError(
  code: string,
  details: { severity: 'blocking' | 'recoverable' | 'validation' | 'degraded'; area: string; operation: string; result?: string },
  random: () => number = Math.random,
): TelemetryEvent | null {
  if (!ERROR_CODE_RE.test(code)) return null;
  const severity = details.severity;
  if (severity === 'validation') return null;
  if (severity === 'recoverable' && random() >= 0.25) return null;
  const correlationId = crypto.randomUUID();
  // console.info is captured by installLogCapture → logs.txt (diagnostics §9).
  console.info(`[telemetry] ${code} ${correlationId}`);
  return recordEvent('omnim.error.shown', {
    code,
    severity,
    area: details.area,
    operation: details.operation,
    result: details.result ?? 'failed',
    correlation_id: correlationId,
  });
}

export function telemetryBuffer(): TelemetryEvent[] {
  return [...loadBuffer()];
}

/** Test hook: clear memory + storage state. */
export function resetTelemetry(): void {
  memoryBuffer = [];
  loaded = true;
  try {
    localStorage.removeItem(BUFFER_KEY);
    localStorage.removeItem(CONSENT_KEY);
  } catch { /* ignore */ }
}
