import { create } from 'zustand';

/** SECURITY_PRIVACY §3 (UI-SEC-02): local capability roles. UI gating hides
 *  commands below the current role; the server enforces the same matrix. */
export type Role = 'viewer' | 'modeler' | 'admin';

const RANK: Record<Role, number> = { viewer: 0, modeler: 1, admin: 2 };

export function roleAllows(role: Role, required: Role = 'viewer'): boolean {
  return RANK[role] >= RANK[required];
}

export function isRole(value: unknown): value is Role {
  return value === 'viewer' || value === 'modeler' || value === 'admin';
}

type RoleState = {
  role: Role;
  loaded: boolean;
  setRole: (role: Role) => void;
  loadRole: () => Promise<void>;
};

export const useRole = create<RoleState>((set) => ({
  role: 'admin',
  loaded: false,
  setRole: (role) => set({ role, loaded: true }),
  loadRole: async () => {
    try {
      const res = await fetch('/api/system', { cache: 'no-store' });
      if (!res.ok) return;
      const info = (await res.json()) as { role?: unknown };
      if (isRole(info.role)) set({ role: info.role, loaded: true });
      else set({ loaded: true });
    } catch {
      /* offline: server enforcement still rejects mutations; keep default */
    }
  },
}));
