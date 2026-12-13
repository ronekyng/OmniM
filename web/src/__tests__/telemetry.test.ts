// @vitest-environment jsdom
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { afterEach, describe, expect, it } from 'vitest';
import {
  EVENT_DEFINITIONS,
  EVENT_SCHEMA_VERSION,
  countBucket,
  getConsent,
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

  it('buckets counts instead of raw numbers', () => {
    expect(countBucket(0)).toBe('0');
    expect(countBucket(3)).toBe('1-9');
    expect(countBucket(42)).toBe('10-99');
    expect(countBucket(600)).toBe('100-999');
    expect(countBucket(5000)).toBe('1000+');
  });
});
