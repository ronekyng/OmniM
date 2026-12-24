// @vitest-environment jsdom
import { describe, expect, it } from 'vitest';
import { buildZip, sanitizeText } from '../shared/diagnostics';

/** FEEDBACK_ERRORS §9 (UI-FBK-10): the bundle is a single ZIP with the four
 *  contract files; the writer is dependency-free (STORE). */

function unzip(bytes: Uint8Array): Record<string, string> {
  const decoder = new TextDecoder();
  const out: Record<string, string> = {};
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  let offset = 0;
  while (offset + 4 <= bytes.length && view.getUint32(offset, true) === 0x04034b50) {
    const size = view.getUint32(offset + 18, true);
    const nameLen = view.getUint16(offset + 26, true);
    const extraLen = view.getUint16(offset + 28, true);
    const name = decoder.decode(bytes.subarray(offset + 30, offset + 30 + nameLen));
    const dataStart = offset + 30 + nameLen + extraLen;
    out[name] = decoder.decode(bytes.subarray(dataStart, dataStart + size));
    offset = dataStart + size;
  }
  return out;
}

describe('diagnostics zip (UI-FBK-10)', () => {
  it('writes a readable ZIP with the contract entry names', () => {
    const encoder = new TextEncoder();
    const zip = buildZip([
      { name: 'manifest.json', data: encoder.encode('{"a":1}') },
      { name: 'logs.txt', data: encoder.encode('line') },
      { name: 'commands.json', data: encoder.encode('[]') },
      { name: 'environment.json', data: encoder.encode('{}') },
    ]);
    const files = unzip(zip);
    expect(Object.keys(files)).toEqual([
      'manifest.json',
      'logs.txt',
      'commands.json',
      'environment.json',
    ]);
    expect(files['manifest.json']).toBe('{"a":1}');
    expect(files['logs.txt']).toBe('line');
  });

  it('sanitizes filesystem paths to <root>/… (TELEMETRY §6)', () => {
    expect(sanitizeText('failed to save /home/user/projects/demo.omni')).toContain('<root>/…');
    expect(sanitizeText('failed to save /home/user/projects/demo.omni')).not.toContain('/home/user');
    expect(sanitizeText('open C:\\Users\\a\\demo.omni failed')).toContain('<root>/…');
    expect(sanitizeText('nothing to hide')).toBe('nothing to hide');
  });

  it('store-mode sizes and the end-of-central-directory record are consistent', () => {
    const encoder = new TextEncoder();
    const entries = [
      { name: 'a.txt', data: encoder.encode('hello') },
      { name: 'b.txt', data: encoder.encode('world!') },
    ];
    const zip = buildZip(entries);
    const view = new DataView(zip.buffer, zip.byteOffset, zip.byteLength);
    const eocd = zip.length - 22;
    expect(view.getUint32(eocd, true)).toBe(0x06054b50);
    expect(view.getUint16(eocd + 10, true)).toBe(2);
    expect(view.getUint32(eocd + 12, true)).toBeGreaterThan(0);
  });
});
