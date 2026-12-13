import { create } from 'zustand';
import { recordError } from './telemetry';

/** COMPATIBILITY §6 (UI-CMP-06): network degradation states.
 *  - `serviceDown`: the local service was unreachable at startup → blocking
 *    screen with a retry action.
 *  - `online: false` while running → persistent banner, saves disabled, and a
 *    backoff retry loop. No offline edit queue — the UI tells the truth. */

type ConnectivityState = {
  online: boolean;
  serviceDown: boolean;
  hasConnected: boolean;
  setOnline: (online: boolean) => void;
  setServiceDown: (down: boolean) => void;
};

export const useConnectivity = create<ConnectivityState>((set) => ({
  online: true,
  serviceDown: false,
  hasConnected: false,
  setOnline: (online) =>
    set((s) => (online ? { online: true, serviceDown: false, hasConnected: true } : { online: false })),
  setServiceDown: (down) => set({ serviceDown: down }),
}));

const BACKOFF_MS = [1000, 2000, 4000, 8000, 15000, 30000];

let started = false;
let retryIndex = 0;
let timer: ReturnType<typeof setTimeout> | null = null;
let probing = false;

export async function probeService(): Promise<boolean> {
  if (probing) return false;
  probing = true;
  try {
    const res = await fetch('/api/health', { cache: 'no-store' });
    return res.ok;
  } catch {
    return false;
  } finally {
    probing = false;
  }
}

function scheduleRetry(): void {
  if (timer) return;
  const delay = BACKOFF_MS[Math.min(retryIndex, BACKOFF_MS.length - 1)];
  retryIndex += 1;
  timer = setTimeout(() => {
    timer = null;
    void checkNow();
  }, delay);
}

async function checkNow(): Promise<void> {
  const ok = await probeService();
  const state = useConnectivity.getState();
  if (ok) {
    retryIndex = 0;
    state.setOnline(true);
  } else {
    if (state.hasConnected) {
      state.setOnline(false);
      // TELEMETRY §4: a blocking coded error when a live session drops.
      recordError('OMNI-NET-0001', {
        severity: 'blocking',
        area: 'net',
        operation: 'health',
      });
    } else {
      state.setServiceDown(true);
    }
    scheduleRetry();
  }
}

/** Call once from `main.tsx` before render. */
export function startConnectivity(): void {
  if (started || typeof window === 'undefined') return;
  started = true;

  window.addEventListener('offline', () => {
    useConnectivity.getState().setOnline(false);
    recordError('OMNI-NET-0001', { severity: 'blocking', area: 'net', operation: 'health' });
  });
  window.addEventListener('online', () => {
    void checkNow();
  });

  void checkNow();
}
