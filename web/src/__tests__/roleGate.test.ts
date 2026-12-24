// SECURITY_PRIVACY §3 (UI-SEC-02): command registry role filtering.
import { describe, expect, it } from 'vitest';
import { filterCommandsForRole } from '../app/commands';
import { buildWorkspaceCommands } from '../app/commands';
import { roleAllows } from '../shared/role';

function registry() {
  const noop = () => {};
  return buildWorkspaceCommands({
    save: noop, undo: noop, redo: noop, delete: noop, selectAll: noop,
    visibleCount: 1, canUndo: true, canRedo: true, selectionCount: 1,
    viewer: { current: null },
    grid: { visible: true, toggle: noop },
    ortho: { toggle: noop },
    transformSpaceSetting: { get: 'world', toggle: noop },
    transformMode: { current: null, set: noop },
    navCycle: noop, create: noop, describeScene: noop, exportDiagnostics: noop,
    online: true, readOnly: false, settings: noop, about: noop,
    navigate: noop, help: noop,
  } as never);
}

describe('role-gated command registry (UI-SEC-02)', () => {
  it('orders roles viewer < modeler < admin', () => {
    expect(roleAllows('admin', 'admin')).toBe(true);
    expect(roleAllows('modeler', 'admin')).toBe(false);
    expect(roleAllows('viewer', 'modeler')).toBe(false);
    expect(roleAllows('modeler', 'modeler')).toBe(true);
    expect(roleAllows('viewer')).toBe(true);
  });

  it('hides commands above the current role instead of disabling them', () => {
    const commands = registry();
    const ids = (role: 'viewer' | 'modeler' | 'admin') =>
      filterCommandsForRole(commands, role).map((c) => c.id);

    const viewer = ids('viewer');
    expect(viewer).toContain('view.fit');
    expect(viewer).toContain('nav.projects');
    expect(viewer).not.toContain('file.save');
    expect(viewer).not.toContain('edit.delete');
    expect(viewer).not.toContain('create.storey');
    expect(viewer).not.toContain('help.diagnostics');

    const modeler = ids('modeler');
    expect(modeler).toContain('file.save');
    expect(modeler).toContain('edit.delete');
    expect(modeler).toContain('create.storey');
    expect(modeler).not.toContain('help.diagnostics');

    const admin = ids('admin');
    expect(admin).toEqual(commands.map((c) => c.id));
    expect(admin).toContain('help.diagnostics');
  });
});
