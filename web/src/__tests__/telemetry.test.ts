// @vitest-environment jsdom
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { afterEach, describe, expect, it } from 'vitest';
import {
  EVENT_DEFINITIONS,
  EVENT_SCHEMA_VERSION,
  countBucket,
  getConsent,
  recordError,
  recordEvent,
  resetTelemetry,
  setConsent,
  telemetryBuffer,
} from '../shared/telemetry';

/** TELEMETRY §2 (UI-TLM-01) + SECURITY_PRIVACY §6 (UI-SEC-05): the code
 *  dictionary must match the contract, and the payload allowlist is the
 *  privacy boundary. */

const DOC = resolve(process.cwd(), '../docs/specification/ui/TELEMETRY.zh-CN.md');

function documentedEvents(): Map<string, string[]> {
  const text = readFileSync(DOC, 'utf-8');
  const out = new Map<string, string[]>();
  for (const line of text.split('\n')) {
    const m = line.match(/^\| `(omnim\.[a-z0-9_.]+)` \|.*\| ([^|]+) \|$/);
    if (m) {
      out.set(
        m[1],
        m[2]
          .split(/[、,]/)
          .map((p) => p.replace(/（[^）]*）/g, '').trim())
          .filter(Boolean),
      );
    }
  }
  return out;
}

afterEach(() => resetTelemetry());

describe('event dictionary (UI-TLM-01)', () => {
  it('matches the documented baseline events', () => {
    const doc = documentedEvents();
    const code = new Map(EVENT_DEFINITIONS.map((d) => [d.name, Object.keys(d.props)]));
    expect([...code.keys()].sort()).toEqual([...doc.keys()].sort());
    for (const [name, props] of doc) {
      expect(new Set(code.get(name)), name).toEqual(new Set(props));
    }
  });

  it('every event carries the schema version', () => {
    for (const definition of EVENT_DEFINITIONS) {
      expect(definition.version).toBe(EVENT_SCHEMA_VERSION);
    }
    const event = recordEvent('omnim.app.start', {
      app_version: '0.1.0',
      locale: 'en-US',
      theme: 'dark',
    });
    expect(event?.schema_version).toBe(EVENT_SCHEMA_VERSION);
  });
});

describe('error events (UI-TLM-03)', () => {
  it('records coded error fields and nothing else', () => {
    const event = recordError('OMNI-IO-0004', {
      severity: 'blocking',
      area: 'save',
      operation: 'project.save',
    });
    expect(event).not.toBeNull();
    expect(Object.keys(event!.props).sort()).toEqual([
      'area', 'code', 'correlation_id', 'operation', 'result', 'severity',
    ]);
    expect(event!.props.code).toBe('OMNI-IO-0004');
    expect(event!.props.correlation_id).toMatch(/^[0-9a-f-]{36}$/);
  });

  it('rejects codes outside the catalogue format', () => {
    expect(recordError('save failed', { severity: 'blocking', area: 'save', operation: 'x' })).toBeNull();
  });

  it('samples: blocking 100%, recoverable 25%, validation 0%', () => {
    expect(recordError('OMNI-NET-0001', { severity: 'blocking', area: 'net', operation: 'health' }, () => 0.99)).not.toBeNull();
    expect(recordError('OMNI-IO-0004', { severity: 'recoverable', area: 'save', operation: 'save' }, () => 0.9)).toBeNull();
    expect(recordError('OMNI-IO-0004', { severity: 'recoverable', area: 'save', operation: 'save' }, () => 0.1)).not.toBeNull();
    expect(recordError('OMNI-API-0001', { severity: 'validation', area: 'project', operation: 'create' }, () => 0)).toBeNull();
  });

  it('writes the correlation id to the captured local log', () => {
    const lines: string[] = [];
    const original = console.info;
    console.info = (...args: unknown[]) => { lines.push(args.join(' ')); };
    try {
      const event = recordError('OMNI-IO-0004', { severity: 'blocking', area: 'save', operation: 'save' });
      expect(lines.join('\n')).toContain(String(event!.props.correlation_id));
    } finally {
      console.info = original;
    }
  });
});

describe('funnel coverage (UI-TLM-02)', () => {
  it('records the onboarding steps in order', () => {
    recordEvent('omnim.app.start', { app_version: '0.1.0', locale: 'en-US', theme: 'dark' });
    recordEvent('omnim.project.create', { template_id: 'sample', unit_system: 'metric' });
    recordEvent('omnim.object.create', { object_type: 'storey', method: 'ribbon' });
    recordEvent('omnim.project.save', { result: 'ok', duration_ms: 12, object_count_bucket: '1-9' });
    recordEvent('omnim.project.open', { source: 'recent', load_ms: 30 });
    const names = telemetryBuffer().map((e) => e.event);
    expect(names).toEqual([
      'omnim.app.start',
      'omnim.project.create',
      'omnim.object.create',
      'omnim.project.save',
      'omnim.project.open',
    ]);
  });
});

describe('consent gate and payload audit (UI-SEC-05)', () => {
  it('defaults to no consent and buffers locally', () => {
    expect(getConsent()).toBeNull();
    recordEvent('omnim.app.start', { app_version: '0.1.0', locale: 'en-US', theme: 'dark' });
    expect(telemetryBuffer()).toHaveLength(1);
  });

  it('refusal discards the local buffer', () => {
    recordEvent('omnim.app.start', { app_version: '0.1.0', locale: 'en-US', theme: 'dark' });
    setConsent('denied');
    expect(telemetryBuffer()).toHaveLength(0);
  });

  it('drops unknown events and unauthorised properties', () => {
    expect(recordEvent('omnim.unknown.event', { x: 1 })).toBeNull();
    const event = recordEvent('omnim.project.open', {
      source: 'recent',
      load_ms: 12,
      object_count_bucket: '1-9',
      // Forbidden payloads: names, paths, free text, geometry.
      name: 'Ground Floor',
      path: '/home/user/project.omnim',
      note: 'a long free text value that must never leave',
      geometry: { vertices: 12 },
    });
    expect(event).not.toBeNull();
    expect(Object.keys(event!.props).sort()).toEqual(['load_ms', 'object_count_bucket', 'source']);
    const json = JSON.stringify(event);
    expect(json).not.toContain('Ground Floor');
    expect(json).not.toContain('/home/user');
    expect(json).not.toContain('vertices');
  });

  it('rejects path-like and long string values even for allowed keys', () => {
    const event = recordEvent('omnim.project.open', {
      source: 'C:\\Users\\a\\project.omnim',
      load_ms: 1,
    });
    expect(event?.props.source).toBeUndefined();
  });

  it('carries a per-session id that is not kept in localStorage', () => {
    const event = recordEvent('omnim.app.start', {
      app_version: '0.1.0',
      locale: 'en-US',
      theme: 'dark',
    });
    expect(event?.session_id).toBeTruthy();
    expect(localStorage.getItem('omnim.telemetry.sid')).toBeNull();
    expect(sessionStorage.getItem('omnim.telemetry.sid')).toBe(event?.session_id);
  });

  it('buckets counts instead of raw numbers', () => {
    expect(countBucket(0)).toBe('0');
    expect(countBucket(3)).toBe('1-9');
    expect(countBucket(42)).toBe('10-99');
    expect(countBucket(600)).toBe('100-999');
    expect(countBucket(5000)).toBe('1000+');
  });
});
