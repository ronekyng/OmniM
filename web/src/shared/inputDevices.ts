/**
 * COMPATIBILITY §5 (UI-CMP-04): 3D mice (3Dconnexion) are explicitly not
 * supported in this version. Browsers only expose HID/USB devices the user has
 * already granted, so detection is best-effort; the About tab always states
 * the policy, and adds a note when a device is actually visible.
 */

const THREECONNEXION_VENDOR = 0x256f;

type WithDevices = {
  getDevices?: () => Promise<Array<{ vendorId?: number }>>;
};

export async function detect3dMouse(): Promise<boolean> {
  const nav = navigator as Navigator & { hid?: WithDevices; usb?: WithDevices };
  for (const api of [nav.hid, nav.usb]) {
    try {
      const devices = (await api?.getDevices?.()) ?? [];
      if (devices.some((d) => d.vendorId === THREECONNEXION_VENDOR)) return true;
    } catch {
      // Permission or platform unavailable — treat as undetected.
    }
  }
  return false;
}
