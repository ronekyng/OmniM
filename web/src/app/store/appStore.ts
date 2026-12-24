import { create } from 'zustand';
import { api } from '../../shared/api';
import type { DependencyReport, StatsResponse, TreeNode } from '../../shared/types';
import type { TransformMode } from '../components/MainToolbar';
import type { VisualMode, MeasureMode, SectionState, MeshInfo } from '../components/ThreeViewer';
import type { CreationForm, CreationPhase, ObjectType, Point3D } from '../../shared/types/creation';
import type { SnapSettings } from '../components/viewer/three/snapSettings';
import { DEFAULT_SNAP_SETTINGS } from '../components/viewer/three/snapSettings';
import { creationReducer, initialCreationState, type CreationAction, type CreationState } from '../../shared/creation/stateMachine';
import { DEFAULT_LAYOUT, loadLayout, resetLayout as resetPersistedLayout, saveLayout } from '../../shared/layout';
import { beginSave, formatClock, initialSaveState, markDirty as markDirtyState, saveFailed, saveSucceeded, type SaveState } from '../../shared/saveState';
import { notify } from '../../shared/toast';
import { t } from '../../shared/i18n';
import { useConnectivity } from '../../shared/connectivity';
import { recordEvent, recordError, countBucket } from '../../shared/telemetry';
import { announce, announceMerged } from '../../shared/announcer';
import { applyTheme, loadTheme, saveTheme, type Theme } from '../../shared/theme';

export type AppState = {
  selectedIds: string[];
  primaryMeshInfo: MeshInfo | null;
  transformMode: TransformMode;
  visualMode: VisualMode;
  /// INT-12 (INTERACTION §10): viewport navigation scheme setting.
  navScheme: 'current' | 'contract';
  section: SectionState;
  measureMode: MeasureMode;
  reloadToken: number;
  /** Active storey view filter (P8-S4); null = show every storey. */
  activeStoreyId: string | null;
  setActiveStorey: (id: string | null) => void;
  /** DATA_INTEGRITY §6 (UI-DAT-08): the on-disk file changed outside the app. */
  externalChange: { changed: boolean; missing: boolean } | null;
  checkExternalFile: () => Promise<void>;
  reloadFromDisk: () => Promise<boolean>;
  /** Incremented to ask the title bar to open Save-as (banner recovery). */
  saveAsRequest: number;
  requestSaveAs: () => void;
  /** DATA_INTEGRITY §2.4 (UI-DAT-09): opening-time dependency report. */
  dependencies: DependencyReport | null;
  dependenciesDismissed: boolean;
  checkDependencies: () => Promise<void>;
  dismissDependencies: () => void;
  relinkSeries: (path: string) => Promise<boolean>;
  /** UI-TLM-06 / UI-SEC-01: settings dialog visibility + tab. */
  settingsOpen: 'general' | 'security' | 'about' | null;
  openSettings: (tab: 'general' | 'security' | 'about') => void;
  closeSettings: () => void;
  /** UI theme (UI-DS-02); persisted to localStorage, applied as data-theme. */
  theme: Theme;
  setTheme: (theme: Theme) => void;
  gridVisible: boolean;
  isOrtho: boolean;
  transformSpace: 'world' | 'local';
  snapSettings: SnapSettings;
  panelMode: 'floating' | 'docked';
  /** Incremented by `resetLayout`; the shell re-reads defaults. */
  layoutResetToken: number;
  cursorWorld: [number, number, number] | null;
  fps: number | null;
  saveState: SaveState;
  transformOpen: boolean;
  visualOpen: boolean;
  tree: TreeNode[];
  stats: StatsResponse | null;
  error: string | null;
  canUndo: boolean;
  canRedo: boolean;
  catalogPanelOpen: boolean;
  domainPanelOpen: Record<string, boolean>;
  /** Current discipline (ribbon + domain-aware drag target), e.g. building. */
  activeDomain: string;
  setActiveDomain: (domain: string) => void;
  creatingExtra: { ifcClass: string; desc: string };
  creationPhase: CreationPhase;
  creationObjectType: ObjectType | null;
  creationPoints: Point3D[];
  creationForm: CreationForm | null;
  creationError: string | null;
};

type AppActions = {
  setSelectedIds: (ids: string[] | ((prev: string[]) => string[])) => void;
  setPrimaryMeshInfo: (info: MeshInfo | null) => void;
  setTransformMode: (mode: TransformMode | ((prev: TransformMode) => TransformMode)) => void;
  setNavScheme: (scheme: 'current' | 'contract') => void;
  setVisualMode: (mode: VisualMode) => void;
  setSection: (section: SectionState | ((prev: SectionState) => SectionState)) => void;
  setMeasureMode: (mode: MeasureMode | ((prev: MeasureMode) => MeasureMode)) => void;
  reloadScene: () => void;
  setGridVisible: (v: boolean | ((prev: boolean) => boolean)) => void;
  setIsOrtho: (v: boolean | ((prev: boolean) => boolean)) => void;
  setTransformSpace: (space: 'world' | 'local') => void;
  setSnapSettings: (settings: SnapSettings | ((prev: SnapSettings) => SnapSettings)) => void;
  setPanelMode: (mode: 'floating' | 'docked') => void;
  resetLayout: () => void;
  setCursorWorld: (point: [number, number, number] | null) => void;
  setFps: (fps: number) => void;
  markDirty: () => void;
  saveProject: () => Promise<boolean>;
  saveProjectAs: (path: string) => Promise<boolean>;
  resetSaveState: () => void;
  setTransformOpen: (v: boolean | ((prev: boolean) => boolean)) => void;
  setVisualOpen: (v: boolean | ((prev: boolean) => boolean)) => void;
  setCatalogPanelOpen: (v: boolean | ((prev: boolean) => boolean)) => void;
  setDomainPanelOpen: (domain: string, v: boolean | ((prev: boolean) => boolean)) => void;
  setCreatingExtra: (extra: { ifcClass: string; desc: string }) => void;
  creationDispatch: (action: CreationAction) => void;
  refresh: () => Promise<void>;
};

function findTreeNode(nodes: TreeNode[], id: string): TreeNode | undefined {
  for (const node of nodes) {
    if (node.id === id) return node;
    const nested = findTreeNode(node.children, id);
    if (nested) return nested;
  }
  return undefined;
}

const creationStateToApp = (cs: CreationState) => ({
  creationPhase: cs.phase,
  creationObjectType: cs.objectType,
  creationPoints: cs.points,
  creationForm: cs.form,
  creationError: cs.error,
});

export const useAppStore = create<AppState & AppActions>((set, get) => {
  let creationState = initialCreationState;

  return {
    selectedIds: [],
    primaryMeshInfo: null,
    transformMode: null as TransformMode,
  /// INT-12 (INTERACTION §10): configurable viewport navigation scheme.
  /// 'current' keeps the shipped pointer behaviour (CODE_DEVIATIONS §7);
  /// 'contract' applies the target table (left inert, middle orbit,
  /// right pan, wheel zoom).
  navScheme: ((): 'current' | 'contract' => {
    try {
      const saved = localStorage.getItem('omnim.nav');
      return saved === 'contract' ? 'contract' : 'current';
    } catch { return 'current'; }
  })(),
    visualMode: 'shaded' as VisualMode,
    section: { enabled: false, axis: 'x', value: 0 },
    measureMode: 'none' as MeasureMode,
    reloadToken: 0,
    activeStoreyId: null,
    externalChange: null,
    saveAsRequest: 0,
    requestSaveAs: () => set((s) => ({ saveAsRequest: s.saveAsRequest + 1 })),
    dependencies: null,
    dependenciesDismissed: false,
    checkDependencies: async () => {
      try {
        const report = await api.projectDependencies();
        // Entering the workspace re-arms the report; a previous session
        // dismissal never hides a newly opened project's dependencies.
        set({ dependencies: report.ok ? null : report, dependenciesDismissed: false });
      } catch {
        /* offline: the connectivity banner owns that state */
      }
    },
    dismissDependencies: () => set({ dependenciesDismissed: true }),
    relinkSeries: async (path) => {
      try {
        await api.loadSeries(path);
      } catch (err) {
        const message = err instanceof Error ? err.message : String(err);
        notify.error(t('shell.deps.relink_failed'), { details: message });
        return false;
      }
      await get().checkDependencies();
      notify.success(t('shell.deps.relink_ok'));
      return true;
    },
    checkExternalFile: async () => {
      try {
        const state = await api.fileCheck();
        if (!state.tracked) return;
        if (state.changed || state.missing) {
          const current = get().externalChange;
          if (!current || current.changed !== state.changed || current.missing !== state.missing) {
            set({ externalChange: { changed: state.changed, missing: state.missing } });
          }
        } else if (get().externalChange !== null) {
          set({ externalChange: null });
        }
      } catch {
        /* offline: the connectivity banner owns that state */
      }
    },
    reloadFromDisk: async () => {
      const current = await api.currentProject();
      if (!current.open || !current.path) return false;
      await api.openProject(current.path);
      set({ externalChange: null });
      await get().refresh();
      get().reloadScene();
      return true;
    },
    settingsOpen: null,
    openSettings: (tab) => set({ settingsOpen: tab }),
    closeSettings: () => set({ settingsOpen: null }),
    theme: loadTheme(),
    gridVisible: true,
    isOrtho: false,
    transformSpace: 'world',
    panelMode: loadLayout().docks.right.mode,
    layoutResetToken: 0,
    cursorWorld: null,
    fps: null,
    saveState: initialSaveState,
    transformOpen: false,
    visualOpen: false,
    snapSettings: DEFAULT_SNAP_SETTINGS,
    tree: [],
    stats: null,
    error: null,
    canUndo: false,
    canRedo: false,
    catalogPanelOpen: false,
    domainPanelOpen: {},
    activeDomain: 'building',
    setActiveDomain: (domain) => set({ activeDomain: domain }),
    creatingExtra: { ifcClass: '', desc: '' },
    creationPhase: 'idle' as CreationPhase,
    creationObjectType: null,
    creationPoints: [],
    creationForm: null,
    creationError: null,

    setSelectedIds: (ids) => {
      const next = typeof ids === 'function'
        ? (ids as (prev: string[]) => string[])(get().selectedIds)
        : ids;
      set({ selectedIds: next });
      // A11Y §9 (UI-A11Y-08): selection announcements on the polite region.
      if (next.length === 1) {
        const node = findTreeNode(get().tree, next[0]);
        if (node) {
          announceMerged(
            'selection',
            t('a11y.announce.selection_single', {
              type: node.ifc_class || node.object_type,
              name: node.name,
            }),
          );
        }
      } else if (next.length > 1) {
        announceMerged('selection', t('a11y.announce.selection_multi', { count: next.length }));
      }
    },
    setPrimaryMeshInfo: (info) => set({ primaryMeshInfo: info }),
    setNavScheme: (scheme) => {
      set({ navScheme: scheme });
      try { localStorage.setItem('omnim.nav', scheme); } catch { /* private mode */ }
    },
    setTransformMode: (mode) => {
      if (typeof mode === 'function') set((s) => ({ transformMode: (mode as (prev: TransformMode) => TransformMode)(s.transformMode) }));
      else set({ transformMode: mode });
    },
    setVisualMode: (mode) => set({ visualMode: mode }),
    setSection: (section) => {
      if (typeof section === 'function') {
        set((s) => ({ section: (section as (prev: SectionState) => SectionState)(s.section) }));
      } else {
        set({ section });
      }
    },
    setMeasureMode: (mode) => {
      if (typeof mode === 'function') set((s) => ({ measureMode: (mode as (prev: MeasureMode) => MeasureMode)(s.measureMode) }));
      else set({ measureMode: mode });
    },
    reloadScene: () => set((s) => ({ reloadToken: s.reloadToken + 1 })),
    setActiveStorey: (id) => set({ activeStoreyId: id }),
    setTheme: (theme) => {
      const from = get().theme;
      saveTheme(theme);
      applyTheme(theme);
      set({ theme });
      if (from !== theme) recordEvent('omnim.theme.change', { from, to: theme });
    },
    setGridVisible: (v) => {
      if (typeof v === 'function') set((s) => ({ gridVisible: (v as (prev: boolean) => boolean)(s.gridVisible) }));
      else set({ gridVisible: v });
    },
    setIsOrtho: (v) => {
      if (typeof v === 'function') set((s) => ({ isOrtho: (v as (prev: boolean) => boolean)(s.isOrtho) }));
      else set({ isOrtho: v });
    },
    setTransformSpace: (space) => set({ transformSpace: space }),
    setSnapSettings: (settings) => {
      if (typeof settings === 'function') set((s) => ({ snapSettings: (settings as (prev: SnapSettings) => SnapSettings)(s.snapSettings) }));
      else set({ snapSettings: settings });
    },
    setPanelMode: (mode) => {
      set({ panelMode: mode });
      const layout = loadLayout();
      saveLayout({ ...layout, docks: { ...layout.docks, right: { ...layout.docks.right, mode } } });
    },
    resetLayout: () => {
      resetPersistedLayout();
      saveLayout(DEFAULT_LAYOUT);
      set((s) => ({ panelMode: 'docked', layoutResetToken: s.layoutResetToken + 1 }));
    },
    setCursorWorld: (point) => set({ cursorWorld: point }),
    setFps: (fps) => set({ fps }),
    markDirty: () => set((s) => ({ saveState: markDirtyState(s.saveState) })),
    saveProject: async () => {
      if (get().saveState.status === 'saving') return false;
      // COMPATIBILITY §6: never claim a save while disconnected.
      if (!useConnectivity.getState().online) return false;
      // DATA_INTEGRITY §6: never overwrite a file that changed on disk.
      if (get().externalChange) {
        notify.error(t('shell.external.title'), {
          code: 'OMNI-IO-0008',
          reason: t('shell.external.reason'),
          recovery: t('shell.external.recovery'),
        });
        return false;
      }
      set((s) => ({ saveState: beginSave(s.saveState) }));
      const startedAt = Date.now();
      try {
        await api.saveProject();
        set({ saveState: saveSucceeded(get().saveState) });
        notify.success(t('shell.save.saved_toast'));
        announce(t('a11y.announce.saved', { time: formatClock(Date.now()) }), 'polite');
        recordEvent('omnim.project.save', {
          result: 'ok',
          duration_ms: Date.now() - startedAt,
          object_count_bucket: countBucket(get().stats?.object_count ?? 0),
        });
        return true;
      } catch (err) {
        const message = err instanceof Error ? err.message : String(err);
        set((s) => ({ saveState: saveFailed(s.saveState, message) }));
        notify.error(t('shell.save.failed'), {
          code: 'OMNI-IO-0004',
          reason: message,
          recovery: t('shell.save.recovery'),
          details: message,
        });
        announce(t('a11y.announce.save_failed', { reason: message }), 'assertive');
        recordEvent('omnim.project.save', {
          result: 'failed',
          duration_ms: Date.now() - startedAt,
          object_count_bucket: countBucket(get().stats?.object_count ?? 0),
        });
        recordError('OMNI-IO-0004', {
          severity: 'recoverable',
          area: 'save',
          operation: 'project.save',
        });
        return false;
      }
    },
    resetSaveState: () => set({ saveState: saveSucceeded(initialSaveState, Date.now()) }),
    saveProjectAs: async (path) => {
      if (get().saveState.status === 'saving') return false;
      set((s) => ({ saveState: beginSave(s.saveState) }));
      try {
        await api.saveProjectAs(path);
        set({ saveState: saveSucceeded(get().saveState) });
        notify.success(t('shell.toast.saved_to', { path }));
        announce(t('a11y.announce.saved', { time: formatClock(Date.now()) }), 'polite');
        return true;
      } catch (err) {
        const message = err instanceof Error ? err.message : String(err);
        set((s) => ({ saveState: saveFailed(s.saveState, message) }));
        notify.error(t('shell.toast.save_as_failed', { message }));
        announce(t('a11y.announce.save_failed', { reason: message }), 'assertive');
        return false;
      }
    },
    setTransformOpen: (v) => {
      if (typeof v === 'function') set((s) => ({ transformOpen: (v as (prev: boolean) => boolean)(s.transformOpen) }));
      else set({ transformOpen: v });
    },
    setVisualOpen: (v) => {
      if (typeof v === 'function') set((s) => ({ visualOpen: (v as (prev: boolean) => boolean)(s.visualOpen) }));
      else set({ visualOpen: v });
    },
    setCatalogPanelOpen: (v) => {
      if (typeof v === 'function') set((s) => ({ catalogPanelOpen: (v as (prev: boolean) => boolean)(s.catalogPanelOpen) }));
      else set({ catalogPanelOpen: v });
    },
    setDomainPanelOpen: (domain, v) => {
      set((s) => ({
        domainPanelOpen: {
          ...s.domainPanelOpen,
          [domain]: typeof v === 'function' ? (v as (prev: boolean) => boolean)(s.domainPanelOpen[domain] ?? false) : v,
        },
      }));
    },
    setCreatingExtra: (extra) => set({ creatingExtra: extra }),

    creationDispatch: (action) => {
      creationState = creationReducer(creationState, action);
      set(creationStateToApp(creationState));
    },

    refresh: async () => {
      set({ error: null });
      try {
        const [nextStats, nextTree, undoStatus] = await Promise.all([
          api.stats(),
          api.tree(),
          api.undoStatus(),
        ]);
        set({
          stats: nextStats,
          tree: nextTree,
          canUndo: undoStatus.can_undo,
          canRedo: undoStatus.can_redo,
        });
      } catch (err) {
        set({ error: err instanceof Error ? err.message : String(err) });
      }
    },
  };
});