/** Single shortcut/command registry (INTERACTION §5, UI-INT-03).
 *
 * `buildWorkspaceCommands` is the ONLY place where the workspace command list
 * is defined; `CommandPalette`, `ShortcutHelp` and the `F1`/`Ctrl+K` flows all
 * consume this array verbatim. No other file may register a global keyboard
 * listener — `scripts/check_ui_contracts.py` enforces the allow-list.
 */
import { recordCommand } from '../shared/diagnostics';
import { roleAllows, type Role } from '../shared/role';

export type PaletteCommand = {
  id: string;
  title: string;
  /** I18N: display keys (title falls back to the English literal). */
  titleKey?: string;
  shortcut?: string;
  scope?: string;
  scopeKey?: string;
  disabled?: boolean;
  /** TELEMETRY §7: context help explaining why a command is disabled. */
  descriptionKey?: string;
  /** SECURITY_PRIVACY §3 (UI-SEC-02): minimum role to see/run this command. */
  requiredRole?: Role;
  run: () => void;
};


type NavTarget = '/projects' | '/series-manager' | '/library-manager';

export function buildWorkspaceCommands(ctx: {
  save: () => void;
  undo: () => void;
  redo: () => void;
  delete: () => void;
  selectAll: () => void;
  visibleCount: number;
  canUndo: boolean;
  canRedo: boolean;
  selectionCount: number;
  viewer: React.RefObject<{ fit: () => void; home: () => void; toggleGrid: () => void; toggleOrtho: () => void; setTransformSpace: (s: 'world' | 'local') => void } | null>;
  grid: { visible: boolean; toggle: () => void };
  ortho: { toggle: () => void };
  transformSpaceSetting: { get: 'world' | 'local'; toggle: () => void };
  transformMode: { current: 'translate' | 'rotate' | 'scale' | null; set: (mode: 'translate' | 'rotate' | 'scale' | null) => void };
  navCycle: () => void;
  create: (objectType: 'storey' | 'door') => void;
  describeScene: () => void;
  exportDiagnostics: () => void;
  /** COMPATIBILITY §6 (UI-CMP-06): saves are disabled while disconnected. */
  online: boolean;
  /** DATA_INTEGRITY §6 (UI-DAT-08): read-only on external modification. */
  readOnly: boolean;
  settings: () => void;
  about: () => void;
  navigate: (to: NavTarget) => void;
  help: () => void;
}): PaletteCommand[] {
  // FEEDBACK_ERRORS §9 (UI-FBK-10): every registry execution is recorded for
  // the diagnostics bundle (id, time, result — never geometry or names).
  const record = (command: PaletteCommand): PaletteCommand => ({
    ...command,
    run: () => {
      try {
        command.run();
        recordCommand(command.id, 'ok');
      } catch (error) {
        recordCommand(command.id, 'error');
        throw error;
      }
    },
  });
  return [
    { id: 'file.save', requiredRole: 'modeler' as Role, titleKey: 'shell.command.file_save', title: 'Save project', shortcut: 'Ctrl/Cmd+S', scope: 'Global', scopeKey: 'shell.scope.global', disabled: !ctx.online || ctx.readOnly, run: ctx.save },
    { id: 'edit.undo', requiredRole: 'modeler' as Role, titleKey: 'shell.command.edit_undo', descriptionKey: 'shell.help_command.undo_disabled', title: 'Undo', shortcut: 'Ctrl/Cmd+Z', scope: 'Global', scopeKey: 'shell.scope.global', disabled: !ctx.canUndo, run: ctx.undo },
    { id: 'edit.redo', requiredRole: 'modeler' as Role, titleKey: 'shell.command.edit_redo', descriptionKey: 'shell.help_command.redo_disabled', title: 'Redo', shortcut: 'Ctrl/Cmd+Shift+Z', scope: 'Global', scopeKey: 'shell.scope.global', disabled: !ctx.canRedo, run: ctx.redo },
    { id: 'edit.delete', requiredRole: 'modeler' as Role, titleKey: 'shell.command.edit_delete', descriptionKey: 'shell.help_command.delete_disabled', title: 'Delete selected objects', shortcut: 'Delete', scope: 'Global', scopeKey: 'shell.scope.global', disabled: ctx.selectionCount === 0, run: ctx.delete },
    { id: 'edit.selectAll', titleKey: 'shell.command.edit_selectall', descriptionKey: 'shell.help_command.select_all_disabled', title: 'Select all visible objects', shortcut: 'Ctrl/Cmd+A', scope: 'Global', scopeKey: 'shell.scope.global', disabled: ctx.visibleCount === 0, run: ctx.selectAll },
    { id: 'view.fit', titleKey: 'shell.command.view_fit', title: 'Fit view', shortcut: 'F', scope: 'Viewport', scopeKey: 'shell.scope.viewport', run: () => ctx.viewer.current?.fit() },
    { id: 'view.home', titleKey: 'shell.command.view_home', title: 'Home view', shortcut: 'H', scope: 'Viewport', scopeKey: 'shell.scope.viewport', run: () => ctx.viewer.current?.home() },
    { id: 'view.grid', titleKey: 'shell.command.view_grid', title: 'Toggle grid', shortcut: 'G', scope: 'Viewport', scopeKey: 'shell.scope.viewport', run: ctx.grid.toggle },
    { id: 'view.ortho', titleKey: 'shell.command.view_ortho', title: 'Toggle orthographic / perspective', shortcut: 'O', scope: 'Viewport', scopeKey: 'shell.scope.viewport', run: ctx.ortho.toggle },
    { id: 'view.space', titleKey: 'shell.command.view_space', title: 'Toggle local / world transform space', shortcut: 'X', scope: 'Viewport', scopeKey: 'shell.scope.viewport', run: ctx.transformSpaceSetting.toggle },
    { id: 'transform.move', titleKey: 'shell.command.transform_move', title: 'Move mode', shortcut: 'W', scope: 'Viewport', scopeKey: 'shell.scope.viewport', run: () => ctx.transformMode.set(ctx.transformMode.current === 'translate' ? null : 'translate') },
    { id: 'transform.rotate', titleKey: 'shell.command.transform_rotate', title: 'Rotate mode', shortcut: 'E', scope: 'Viewport', scopeKey: 'shell.scope.viewport', run: () => ctx.transformMode.set(ctx.transformMode.current === 'rotate' ? null : 'rotate') },
    { id: 'create.storey', requiredRole: 'modeler' as Role, titleKey: 'shell.command.create_storey', title: 'Create storey', scope: 'Create', scopeKey: 'shell.scope.create', run: () => ctx.create('storey') },
    { id: 'create.door', requiredRole: 'modeler' as Role, titleKey: 'shell.command.create_door', title: 'Create door', scope: 'Create', scopeKey: 'shell.scope.create', run: () => ctx.create('door') },
    { id: 'nav.projects', titleKey: 'shell.command.nav_projects', title: 'Go to projects', scope: 'Navigation', scopeKey: 'shell.scope.navigation', run: () => ctx.navigate('/projects') },
    { id: 'nav.series', titleKey: 'shell.command.nav_series', title: 'Open Series Manager', scope: 'Navigation', scopeKey: 'shell.scope.navigation', run: () => ctx.navigate('/series-manager') },
    { id: 'nav.library', titleKey: 'shell.command.nav_library', title: 'Open Library Manager', scope: 'Navigation', scopeKey: 'shell.scope.navigation', run: () => ctx.navigate('/library-manager') },
    // INT-12 (INTERACTION §10): the configurable navigation scheme lives in
    // the registry so it is discoverable/fixed like every other command.
    { id: 'view.nav', titleKey: 'shell.command.view_nav', title: 'Viewport navigation scheme', scope: 'Viewport', scopeKey: 'shell.scope.viewport', run: () => ctx.navCycle() },
    { id: 'help.shortcuts', titleKey: 'shell.command.help_shortcuts', title: 'Keyboard shortcuts', shortcut: 'F1', scope: 'Help', scopeKey: 'shell.scope.help', run: ctx.help },
    // A11Y §6: canvas-only content needs a textual scene summary action.
    { id: 'view.describeScene', titleKey: 'shell.command.view_describescene', title: 'Describe scene', scope: 'Viewport', scopeKey: 'shell.scope.viewport', run: ctx.describeScene },
    // FEEDBACK_ERRORS §9 (UI-FBK-10): export the diagnostics bundle.
    { id: 'help.diagnostics', requiredRole: 'admin' as Role, titleKey: 'shell.command.help_diagnostics', title: 'Export diagnostics bundle', scope: 'Help', scopeKey: 'shell.scope.help', run: ctx.exportDiagnostics },
    { id: 'help.settings', titleKey: 'shell.command.help_settings', title: 'Settings and about', scope: 'Help', scopeKey: 'shell.scope.help', run: ctx.settings },
    { id: 'help.about', titleKey: 'shell.command.help_about', title: 'About OmniM', scope: 'Help', scopeKey: 'shell.scope.help', run: ctx.about },
  ].map(record);
}

/** SECURITY_PRIVACY §3 (UI-SEC-02): filter the registry before rendering —
 *  commands above the current role are hidden, not shown disabled. */
export function filterCommandsForRole(commands: PaletteCommand[], role: Role): PaletteCommand[] {
  return commands.filter((command) => roleAllows(role, command.requiredRole ?? 'viewer'));
}
