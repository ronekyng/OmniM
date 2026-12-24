// @vitest-environment jsdom
import { afterEach, describe, expect, it, vi } from 'vitest';
import { detect3dMouse } from '../shared/inputDevices';

/** COMPATIBILITY §5 (UI-CMP-04): 3D mouse detection is best-effort — the
 *  policy statement is always shown; detection only adds a note. */

function setDevices(devices: { hid?: { vendorId: number }[]; usb?: { vendorId: number }[] }) {
  const nav = navigator as unknown as {
    hid?: { getDevices: () => Promise<{ vendorId: number }[]> };
    usb?: { getDevices: () => Promise<{ vendorId: number }[]> };
  };
  Object.defineProperty(nav, 'hid', {
    value: devices.hid ? { getDevices: async () => devices.hid! } : undefined,
    configurable: true,
  });
  Object.defineProperty(nav, 'usb', {
    value: devices.usb ? { getDevices: async () => devices.usb! } : undefined,
    configurable: true,
  });
}

afterEach(() => {
  vi.restoreAllMocks();
});

describe('3D mouse detection (UI-CMP-04)', () => {
  it('detects a 3Dconnexion HID device', async () => {
    setDevices({ hid: [{ vendorId: 0x256f }] });
    await expect(detect3dMouse()).resolves.toBe(true);
  });

  it('ignores other vendors', async () => {
    setDevices({ hid: [{ vendorId: 0x046d }], usb: [{ vendorId: 0x1234 }] });
    await expect(detect3dMouse()).resolves.toBe(false);
  });

  it('handles the absence of WebHID/WebUSB', async () => {
    setDevices({});
    await expect(detect3dMouse()).resolves.toBe(false);
  });

  it('handles a rejected getDevices call', async () => {
    const nav = navigator as unknown as { hid?: { getDevices: () => Promise<never> } };
    Object.defineProperty(nav, 'hid', {
      value: { getDevices: () => Promise.reject(new Error('denied')) },
      configurable: true,
    });
    await expect(detect3dMouse()).resolves.toBe(false);
  });
});
