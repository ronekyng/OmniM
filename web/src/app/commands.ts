/** Single shortcut/command registry (INTERACTION §5, UI-INT-03).
 *
 * `buildWorkspaceCommands` is the ONLY place where the workspace command list
 * is defined; `CommandPalette`, `ShortcutHelp` and the `F1`/`Ctrl+K` flows all
 * consume this array verbatim. No other file may register a global keyboard
 * listener — `scripts/check_ui_contracts.py` enforces the allow-list.
 */
import { recordCommand } from '../shared/diagnostics';

export type PaletteCommand = {
  id: string;
  title: string;
  shortcut?: string;
  scope?: string;
  disabled?: boolean;
  /** TELEMETRY §7: context help explaining why a command is disabled. */
  descriptionKey?: string;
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
    { id: 'file.save', title: 'Save project', shortcut: 'Ctrl/Cmd+S', scope: 'Global', disabled: !ctx.online, run: ctx.save },
    { id: 'edit.undo', descriptionKey: 'help.command.undo_disabled', title: 'Undo', shortcut: 'Ctrl/Cmd+Z', scope: 'Global', disabled: !ctx.canUndo, run: ctx.undo },
    { id: 'edit.redo', descriptionKey: 'help.command.redo_disabled', title: 'Redo', shortcut: 'Ctrl/Cmd+Shift+Z', scope: 'Global', disabled: !ctx.canRedo, run: ctx.redo },
    { id: 'edit.delete', descriptionKey: 'help.command.delete_disabled', title: 'Delete selected objects', shortcut: 'Delete', scope: 'Global', disabled: ctx.selectionCount === 0, run: ctx.delete },
    { id: 'edit.selectAll', descriptionKey: 'help.command.select_all_disabled', title: 'Select all visible objects', shortcut: 'Ctrl/Cmd+A', scope: 'Global', disabled: ctx.visibleCount === 0, run: ctx.selectAll },
    { id: 'view.fit', title: 'Fit view', shortcut: 'F', scope: 'Viewport', run: () => ctx.viewer.current?.fit() },
    { id: 'view.home', title: 'Home view', shortcut: 'H', scope: 'Viewport', run: () => ctx.viewer.current?.home() },
    { id: 'view.grid', title: 'Toggle grid', shortcut: 'G', scope: 'Viewport', run: ctx.grid.toggle },
    { id: 'view.ortho', title: 'Toggle orthographic / perspective', shortcut: 'O', scope: 'Viewport', run: ctx.ortho.toggle },
    { id: 'view.space', title: 'Toggle local / world transform space', shortcut: 'X', scope: 'Viewport', run: ctx.transformSpaceSetting.toggle },
    { id: 'transform.move', title: 'Move mode', shortcut: 'W', scope: 'Viewport', run: () => ctx.transformMode.set(ctx.transformMode.current === 'translate' ? null : 'translate') },
    { id: 'transform.rotate', title: 'Rotate mode', shortcut: 'E', scope: 'Viewport', run: () => ctx.transformMode.set(ctx.transformMode.current === 'rotate' ? null : 'rotate') },
    { id: 'create.storey', title: 'Create storey', scope: 'Create', run: () => ctx.create('storey') },
    { id: 'create.door', title: 'Create door', scope: 'Create', run: () => ctx.create('door') },
    { id: 'nav.projects', title: 'Go to projects', scope: 'Navigation', run: () => ctx.navigate('/projects') },
    { id: 'nav.series', title: 'Open Series Manager', scope: 'Navigation', run: () => ctx.navigate('/series-manager') },
    { id: 'nav.library', title: 'Open Library Manager', scope: 'Navigation', run: () => ctx.navigate('/library-manager') },
    // INT-12 (INTERACTION §10): the configurable navigation scheme lives in
    // the registry so it is discoverable/fixed like every other command.
    { id: 'view.nav', title: 'Viewport navigation scheme', scope: 'Viewport', run: () => ctx.navCycle() },
    { id: 'help.shortcuts', title: 'Keyboard shortcuts', shortcut: 'F1', scope: 'Help', run: ctx.help },
    // A11Y §6: canvas-only content needs a textual scene summary action.
    { id: 'view.describeScene', title: 'Describe scene', scope: 'Viewport', run: ctx.describeScene },
    // FEEDBACK_ERRORS §9 (UI-FBK-10): export the diagnostics bundle.
    { id: 'help.diagnostics', title: 'Export diagnostics bundle', scope: 'Help', run: ctx.exportDiagnostics },
    { id: 'help.settings', title: 'Settings and about', scope: 'Help', run: ctx.settings },
    { id: 'help.about', title: 'About OmniM', scope: 'Help', run: ctx.about },
  ].map(record);
}
