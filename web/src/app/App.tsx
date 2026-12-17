import { lazy, Suspense, useEffect, useMemo, useRef, useCallback, useState } from 'react';
import { Routes, Route, useNavigate, useLocation } from 'react-router-dom';
import { api } from '../shared/api';
import { MainToolbar } from './components/MainToolbar';
import { SectionPanel } from './components/SectionPanel';
import { StoreyViewSelect } from './components/StoreyViewSelect';
import { ProjectsPage } from './ProjectsPage';
import { LeftDock } from './layout/LeftDock';
import { TitleBar } from './components/TitleBar';
import { StatusBar } from './components/StatusBar';
import { ErrorBoundary } from './components/ErrorBoundary';
import { useConfirm } from './components/ConfirmDialog';
import { usePaletteStore } from './store/paletteStore';
import { SecurityBanner } from './components/SecurityBanner';
import { useConnectivity, probeService } from '../shared/connectivity';
import { SettingsDialog } from './components/SettingsDialog';
import { ExternalChangeBanner } from './components/ExternalChangeBanner';
import { DependencyBanner } from './components/DependencyBanner';
import { downloadDiagnostics } from '../shared/diagnostics';
import { shouldWarnBeforeUnload } from '../shared/saveState';
import { analyzeDeleteImpact, formatDeleteImpact } from '../shared/deleteImpact';
import type { ThreeViewerHandle } from './components/ThreeViewer';
// PRF-01/06 (PERFORMANCE §3/§6): three.js dominates the initial chunk; the
// shell mounts first and the viewport loads asynchronously.
const ThreeViewer = lazy(() =>
  import('./components/ThreeViewer').then((m) => ({ default: m.ThreeViewer })),
);
import { ViewCube3D } from './components/ViewCube3D';
import { ToastContainer } from './components/ToastContainer';
import { LiveAnnouncer } from './components/LiveAnnouncer';
import { IcoMove, IcoRotate, IcoShaded, IcoWireframe, IcoHiddenLine, IcoRealistic, IcoSection, IcoFit, IcoHome, IcoGrid, IcoLocal, IcoOrtho, IcoMeasureDist, IcoMeasureAngle, IcoMeasureArea, IcoXray, IcoSnap } from './components/Icons';
import { useToastApi } from '../shared/toast';
const ComponentEditorPage = lazy(() => import('../sketch/ComponentEditorPage').then((m) => ({ default: m.ComponentEditorPage })));
const SeriesManagerPage = lazy(() => import('../series/SeriesManagerPage').then((mod) => ({ default: mod.SeriesManagerPage })));
const LibraryManagerPage = lazy(() => import('../library/LibraryManagerPage').then((mod) => ({ default: mod.LibraryManagerPage })));
import { useAppStore } from './store/appStore';
import { pickModeForForm, applyPointsToForm, createInitialForm } from '../shared/types/creation';
import { registerDefaultPanels } from './panels/defaultPanels';
import { AppLayout } from './layout/AppLayout';
import { PanelSlot } from './panels/PanelRegistry';
import { ThreeViewerContext } from './context/ThreeViewerContext';
import type { ReactNode } from 'react';
import { applyTheme } from '../shared/theme';
import { CommandPalette } from './components/CommandPalette';
import { buildWorkspaceCommands, filterCommandsForRole } from './commands';
import { roleAllows, useRole } from '../shared/role';
import { announce } from '../shared/announcer';
import { ShortcutHelp } from './components/ShortcutHelp';
import { LeaveGuardDialog } from './components/LeaveGuardDialog';
import { useI18n, hasMessage } from '../shared/i18n';

const FOCUS_REGIONS = [
  '.main-toolbar',
  '.dock-tabs',
  '#left-dock-panel',
  '.three-viewer',
  '.properties-panel',
  '.omni-panel',
  '.status-bar',
];

function firstFocusable(region: Element): HTMLElement | null {
  return (
    Array.from(
      region.querySelectorAll<HTMLElement>(
        'button, [href], input, select, textarea, [tabindex]:not([tabindex="-1"])',
      ),
    ).find((el) => !el.hasAttribute('disabled') && el.getClientRects().length > 0) ?? null
  );
}

/** A11Y §4: F6 / Shift+F6 cycle the seven shell regions. */
function focusNextRegion(delta: 1 | -1) {
  const active = document.activeElement;
  let index = -1;
  FOCUS_REGIONS.forEach((selector, i) => {
    const region = document.querySelector(selector);
    if (region && active && region.contains(active)) index = i;
  });
  for (let step = 1; step <= FOCUS_REGIONS.length; step += 1) {
    const i = (index + delta * step + FOCUS_REGIONS.length * 2) % FOCUS_REGIONS.length;
    const region = document.querySelector(FOCUS_REGIONS[i]);
    const target = region ? firstFocusable(region) : null;
    if (target) {
      target.focus();
      return;
    }
  }
}

/** Dev/e2e aid (UI-FBK-06): workspace route crash for boundary tests. */
function CrashRoutePanel(): ReactNode {
  throw new Error('crash-test fixture: route threw while rendering');
}

export function App() {
  const toast = useToastApi();
  const { t } = useI18n();
  const navigate = useNavigate();
  const location = useLocation();
  const isMain = location.pathname === '/' || location.pathname === '';
  const crashRoute =
    isMain &&
    typeof window !== 'undefined' &&
    window.sessionStorage.getItem('omnim.crashTest') === 'route';
  const viewerRef = useRef<ThreeViewerHandle>(null);

  // PERF: per-slice selectors — a whole-store subscription here re-rendered
  // the entire workspace on every store write (cursorWorld fires per pointer
  // move), which dominated interaction latency (PRF-02).
  const { selectedIds, tree, stats, error, canUndo, canRedo, transformMode, visualMode, section, measureMode, transformOpen, visualOpen, panelMode, gridVisible, isOrtho, transformSpace, reloadToken, creationPhase, creationForm, creationPoints, snapSettings, navScheme, saveState, theme, domainPanelOpen, catalogPanelOpen,
    setSelectedIds, setTransformMode, setVisualMode,
    setSection, setMeasureMode, setPanelMode,
    setTransformOpen, setVisualOpen,
    setGridVisible, setIsOrtho, setTransformSpace,
    setSnapSettings,
    setNavScheme,
    creationDispatch,
    refresh, reloadScene, markDirty, saveProject,
    setCursorWorld, setFps,
  } = {
    selectedIds: useAppStore((s) => s.selectedIds), tree: useAppStore((s) => s.tree), stats: useAppStore((s) => s.stats), error: useAppStore((s) => s.error), canUndo: useAppStore((s) => s.canUndo), canRedo: useAppStore((s) => s.canRedo), transformMode: useAppStore((s) => s.transformMode), visualMode: useAppStore((s) => s.visualMode), section: useAppStore((s) => s.section), measureMode: useAppStore((s) => s.measureMode), transformOpen: useAppStore((s) => s.transformOpen), visualOpen: useAppStore((s) => s.visualOpen), panelMode: useAppStore((s) => s.panelMode), gridVisible: useAppStore((s) => s.gridVisible), isOrtho: useAppStore((s) => s.isOrtho), transformSpace: useAppStore((s) => s.transformSpace), reloadToken: useAppStore((s) => s.reloadToken), creationPhase: useAppStore((s) => s.creationPhase), creationForm: useAppStore((s) => s.creationForm), creationPoints: useAppStore((s) => s.creationPoints), snapSettings: useAppStore((s) => s.snapSettings), navScheme: useAppStore((s) => s.navScheme), saveState: useAppStore((s) => s.saveState), theme: useAppStore((s) => s.theme),
    domainPanelOpen: useAppStore((s) => s.domainPanelOpen),
    catalogPanelOpen: useAppStore((s) => s.catalogPanelOpen),
    setSelectedIds: useAppStore((s) => s.setSelectedIds),
    setTransformMode: useAppStore((s) => s.setTransformMode),
    setVisualMode: useAppStore((s) => s.setVisualMode),
    setSection: useAppStore((s) => s.setSection),
    setMeasureMode: useAppStore((s) => s.setMeasureMode),
    setPanelMode: useAppStore((s) => s.setPanelMode),
    setTransformOpen: useAppStore((s) => s.setTransformOpen),
    setVisualOpen: useAppStore((s) => s.setVisualOpen),
    setGridVisible: useAppStore((s) => s.setGridVisible),
    setIsOrtho: useAppStore((s) => s.setIsOrtho),
    setTransformSpace: useAppStore((s) => s.setTransformSpace),
    setSnapSettings: useAppStore((s) => s.setSnapSettings),
    setNavScheme: useAppStore((s) => s.setNavScheme),
    creationDispatch: useAppStore((s) => s.creationDispatch),
    refresh: useAppStore((s) => s.refresh),
    reloadScene: useAppStore((s) => s.reloadScene),
    markDirty: useAppStore((s) => s.markDirty),
    saveProject: useAppStore((s) => s.saveProject),
    setCursorWorld: useAppStore((s) => s.setCursorWorld),
    setFps: useAppStore((s) => s.setFps),
  };
  const confirm = useConfirm();
  const activeStoreyId = useAppStore((s) => s.activeStoreyId);
  const storeyName = useMemo(() => {
    if (!activeStoreyId) return null;
    const walk = (nodes: typeof tree): string | null => {
      for (const node of nodes) {
        if (node.id === activeStoreyId) return node.name;
        const hit = node.children ? walk(node.children) : null;
        if (hit) return hit;
      }
      return null;
    };
    return walk(tree);
  }, [activeStoreyId, tree]);
  const [helpOpen, setHelpOpen] = useState(false);
  const online = useConnectivity((s) => s.online);
  const serviceDown = useConnectivity((s) => s.serviceDown);
  const setOnline = useConnectivity((s) => s.setOnline);
  const wasOnline = useRef(true);
  useEffect(() => {
    if (online && !wasOnline.current) toast.success(t('shell.offline.reconnected'));
    wasOnline.current = online;
  }, [online, toast, t]);
  const externalChange = useAppStore((s) => s.externalChange);
  const checkExternalFile = useAppStore((s) => s.checkExternalFile);
  const checkDependencies = useAppStore((s) => s.checkDependencies);
  useEffect(() => {
    // DATA_INTEGRITY §2.4 (UI-DAT-09): report missing dependencies on open.
    if (location.pathname !== '/') return;
    void checkDependencies();
  }, [location.pathname, checkDependencies]);
  useEffect(() => {
    // DATA_INTEGRITY §6: on focus and every 30 s while in the workspace.
    if (location.pathname !== '/') return;
    const check = () => void checkExternalFile();
    check();
    const timer = setInterval(check, 30_000);
    window.addEventListener('focus', check);
    return () => {
      clearInterval(timer);
      window.removeEventListener('focus', check);
    };
  }, [location.pathname, checkExternalFile]);
  const settingsOpen = useAppStore((s) => s.settingsOpen);
  const openSettings = useAppStore((s) => s.openSettings);
  const closeSettings = useAppStore((s) => s.closeSettings);
  // DATA_INTEGRITY §3.3: all in-app navigations away from the workspace funnel
  // through one guard so the three-way choice is identical everywhere.
  const [leaveTarget, setLeaveTarget] = useState<string | null>(null);
  const [leaveBusy, setLeaveBusy] = useState(false);

  const requestNavigate = useCallback((to: string) => {
    if (isMain && shouldWarnBeforeUnload(useAppStore.getState().saveState)) {
      setLeaveTarget(to);
      return;
    }
    navigate(to);
  }, [isMain, navigate]);

  const leaveSave = useCallback(() => {
    void (async () => {
      setLeaveBusy(true);
      try {
        await useAppStore.getState().saveProject();
        const state = useAppStore.getState().saveState;
        if (state.status === 'failed') {
          toast.error(state.error ?? 'Save failed');
          return; // stay and show the error (§3.3 rule: on failure stay)
        }
        const target = leaveTarget ?? '/projects';
        setLeaveTarget(null);
        navigate(target);
      } finally {
        setLeaveBusy(false);
      }
    })();
  }, [leaveTarget, navigate, toast]);

  const leaveDiscard = useCallback(() => {
    const target = leaveTarget ?? '/projects';
    setLeaveTarget(null);
    navigate(target);
  }, [leaveTarget, navigate]);

  async function deleteSelected() {
    if (selectedIds.length === 0) return;
    // INTERACTION §7.3: state scope, child impact and undo before deleting.
    const impact = analyzeDeleteImpact(tree, selectedIds);
    const ok = await confirm({
      title: selectedIds.length === 1 ? 'Delete object?' : `Delete ${selectedIds.length} objects?`,
      message: formatDeleteImpact(impact),
      confirmLabel: 'Delete',
      danger: true,
    });
    if (!ok) return;
    for (const id of selectedIds) {
      try {
        await api.deleteObject(id);
      } catch (err) {
        toast.error(`Delete failed for ${id}: ${err instanceof Error ? err.message : String(err)}`);
        return;
      }
    }
    setSelectedIds([]);
    markDirty();
    toast.success(selectedIds.length === 1 ? 'Object deleted' : `${selectedIds.length} objects deleted`);
    refresh();
    reloadScene();
  }

  useEffect(() => {
    if (!shouldWarnBeforeUnload(saveState)) return;
    const onBeforeUnload = (event: BeforeUnloadEvent) => {
      event.preventDefault();
      event.returnValue = '';
    };
    window.addEventListener('beforeunload', onBeforeUnload);
    return () => window.removeEventListener('beforeunload', onBeforeUnload);
  }, [saveState.status]);

  useEffect(() => { registerDefaultPanels(); }, []);
  useEffect(() => { applyTheme(theme); }, [theme]);
  useEffect(() => {
    // UI-DAT-01: the workspace is only reachable after an explicit open/new.
    // The server tracks whether this session has one; a restart lands here.
    if (!isMain) return;
    let cancelled = false;
    api.currentProject()
      .then((session) => {
        if (!cancelled && !session.open) navigate('/projects', { replace: true });
      })
      .catch(() => { /* the workspace will surface the connection error */ });
    return () => { cancelled = true; };
  }, [isMain, navigate]);
  useEffect(() => { refresh(); reloadScene(); }, []);
  useEffect(() => { if (isMain) { refresh(); reloadScene(); } }, [location.pathname]);

  // INT-12 (INTERACTION §10): keep the viewport navigation scheme applied
  // whenever the workspace mounts or the setting flips.
  useEffect(() => {
    if (!isMain) return;
    viewerRef.current?.applyNavScheme(navScheme);
  }, [isMain, navScheme, reloadToken]);

  const previousPathRef = useRef(location.pathname);
  useEffect(() => {
    if (previousPathRef.current === location.pathname) return;
    previousPathRef.current = location.pathname;
    // A11Y §4: a route change moves focus to the page heading.
    requestAnimationFrame(() => {
      // Never steal focus from an error fallback that is already announcing.
      if (document.querySelector('.error-boundary')) return;
      const target = document.querySelector<HTMLElement>('[data-page-heading], h1');
      if (!target) return;
      if (!target.hasAttribute('tabindex')) target.setAttribute('tabindex', '-1');
      target.focus();
    });
  }, [location.pathname]);

  const role = useRole((s) => s.role);
  const loadRole = useRole((s) => s.loadRole);
  useEffect(() => {
    void loadRole();
  }, [loadRole]);

  useEffect(() => {
    const handleKeyDown = (event: KeyboardEvent) => {
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'k') {
        event.preventDefault();
        usePaletteStore.getState().setOpen(true);
        return;
      }
      // TELEMETRY §7 (UI-TLM-06): `?` explains the focused panel/region.
      if (event.key === '?') {
        const target = event.target as HTMLElement | null;
        const tag = target?.tagName?.toLowerCase();
        if (tag === 'input' || tag === 'textarea' || tag === 'select' || target?.isContentEditable) return;
        event.preventDefault();
        const holder = (document.activeElement as HTMLElement | null)?.closest('[data-help]') as HTMLElement | null;
        const key = holder?.dataset.help;
        if (key && hasMessage(key)) {
          toast.info(t(key as never));
          return;
        }
        toast.info(t('shell.help_command.generic', {
          title: (document.activeElement as HTMLElement | null)?.getAttribute('aria-label')
            ?? (document.activeElement as HTMLElement | null)?.tagName?.toLowerCase()
            ?? '—',
          scope: holder?.className ?? 'workspace',
        }));
        return;
      }
      if (event.key === 'F1') {
        event.preventDefault();
        setHelpOpen(true);
        return;
      }
      if (event.key === 'F6') {
        event.preventDefault();
        focusNextRegion(event.shiftKey ? -1 : 1);
        return;
      }
      if (event.target instanceof HTMLInputElement || event.target instanceof HTMLTextAreaElement) return;
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'a') {
        event.preventDefault();
        const treeIds = Array.from(document.querySelectorAll('[role="tree"] [data-node-id]'))
          .map((el) => el.getAttribute('data-node-id'))
          .filter((id): id is string => !!id);
        setSelectedIds(treeIds.length > 0 ? treeIds : (viewerRef.current?.getVisibleIds() ?? []));
        return;
      }
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'z') {
        event.preventDefault();
        if (!roleAllows(role, 'modeler')) return;
        if (event.shiftKey) void redoCommand();
        else void undoCommand();
        return;
      }
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'y') {
        event.preventDefault();
        if (!roleAllows(role, 'modeler')) return;
        void redoCommand();
        return;
      }
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 's') {
        event.preventDefault();
        if (!roleAllows(role, 'modeler')) return;
        void saveProject();
        return;
      }
      switch (event.key.toLowerCase()) {
        case 'w':
          if (!roleAllows(role, 'modeler')) return;
          setTransformMode((prev) => prev === 'translate' ? null : 'translate');
          break;
        case 'e':
          if (!roleAllows(role, 'modeler')) return;
          setTransformMode((prev) => prev === 'rotate' ? null : 'rotate');
          break;
        case 'f': viewerRef.current?.fit(); break;
        case 'h': viewerRef.current?.home(); break;
        case 'g':
          viewerRef.current?.toggleGrid();
          setGridVisible((v) => !v);
          break;
        case 'o':
          viewerRef.current?.toggleOrtho();
          setIsOrtho((v) => !v);
          break;
        case 'x':
          viewerRef.current?.setTransformSpace(transformSpace === 'world' ? 'local' : 'world');
          setTransformSpace(transformSpace === 'world' ? 'local' : 'world');
          break;
        case 'delete':
        case 'backspace':
          if (!roleAllows(role, 'modeler')) return;
          // While picking, backspace is an undo of the last picked point,
          // not a delete of scene objects.
          if (event.key.toLowerCase() === 'backspace' && creationPhase === 'picking') {
            creationDispatch({ type: 'removeLastPoint' });
            break;
          }
          void deleteSelected().catch((err) => toast.error(err instanceof Error ? err.message : String(err)));
          break;
        case 'escape':
          if (creationPhase === 'picking' || creationPhase === 'configuring' || creationPhase === 'error') {
            creationDispatch({ type: 'cancelCreation' });
          } else {
            setSelectedIds([]);
          }
          break;
        case 'enter':
          if (creationPhase === 'picking' && creationForm) {
            const mode = pickModeForForm(creationForm);
            if ((mode.mode === 'polyline' || mode.mode === 'polygon') && creationPoints.length >= (mode.mode === 'polygon' ? 3 : 2)) {
              const form = applyPointsToForm(creationForm, creationPoints);
              creationDispatch({ type: 'completePicking', form });
            }
          }
          break;
      }
    };
    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, [selectedIds, transformSpace, creationPhase, creationPoints, creationForm, role]);

  const transformRef = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!transformOpen) return;
    const handler = (e: MouseEvent) => {
      if (transformRef.current && !transformRef.current.contains(e.target as Node)) {
        setTransformOpen(false);
      }
    };
    document.addEventListener('mousedown', handler);
    return () => document.removeEventListener('mousedown', handler);
  }, [transformOpen]);

  const visualRef = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!visualOpen) return;
    const handler = (e: MouseEvent) => {
      if (visualRef.current && !visualRef.current.contains(e.target as Node)) {
        setVisualOpen(false);
      }
    };
    document.addEventListener('mousedown', handler);
    return () => document.removeEventListener('mousedown', handler);
  }, [visualOpen]);

  const undoCommand = async () => {
    await api.undo();
    markDirty();
    refresh();
    reloadScene();
  };
  const redoCommand = async () => {
    await api.redo();
    markDirty();
    refresh();
    reloadScene();
  };

  // INTERACTION §5 (INT-03): the single registry lives in `app/commands.ts`.
  const commands = buildWorkspaceCommands({
    save: () => void saveProject(),
    undo: () => void undoCommand(),
    redo: () => void redoCommand(),
    delete: () => void deleteSelected(),
    selectAll: () => {
      // INTERACTION §3: select every object listed in the tree (respects search
      // and expansion); fall back to the rendered meshes when no tree is shown.
      const treeIds = Array.from(document.querySelectorAll('[role="tree"] [data-node-id]'))
        .map((el) => el.getAttribute('data-node-id'))
        .filter((id): id is string => !!id);
      setSelectedIds(treeIds.length > 0 ? treeIds : (viewerRef.current?.getVisibleIds() ?? []));
    },
    visibleCount: viewerRef.current?.getVisibleIds().length ?? 0,
    canUndo,
    canRedo,
    selectionCount: selectedIds.length,
    viewer: viewerRef,
    grid: { visible: gridVisible, toggle: () => { setGridVisible((v) => !v); viewerRef.current?.toggleGrid(); } },
    ortho: { toggle: () => { setIsOrtho((v) => !v); viewerRef.current?.toggleOrtho(); } },
    transformSpaceSetting: { get: transformSpace, toggle: () => { const next = transformSpace === 'world' ? 'local' : 'world'; setTransformSpace(next); viewerRef.current?.setTransformSpace(next); } },
    transformMode: { current: transformMode, set: (mode) => setTransformMode(mode) },
    navCycle: () => {
      const next = navScheme === 'contract' ? 'current' : 'contract';
      setNavScheme(next);
      toast.success(next === 'contract' ? 'Viewport nav: contract target (left inert · middle orbit · right pan)' : 'Viewport nav: shipped scheme (left pan · middle dolly · right rotate)');
    },
    create: (objectType) => creationDispatch({ type: 'completePicking', form: createInitialForm(objectType, []) }),
    describeScene: () => toast.success(t('a11y.describe_scene', {
      count: stats?.object_count ?? 0,
      selected: selectedIds.length,
      camera: isOrtho ? t('a11y.camera.ortho') : t('a11y.camera.perspective'),
      storey: storeyName ?? t('a11y.viewport.storey_all'),
    })),
    navigate: requestNavigate,
    help: () => setHelpOpen(true),
    // UI-TLM-06 / UI-SEC-01: one settings surface hosts general, security and
    // about (versions, GPU, license, release notes).
    online,
    readOnly: externalChange !== null,
    settings: () => openSettings('general'),
    about: () => openSettings('about'),
    exportDiagnostics: () => {
      void downloadDiagnostics()
        .then(() => toast.success(t('shell.diagnostics.export.done')))
        .catch((error: unknown) => {
          console.error('diagnostics export failed', error);
          toast.error(t('shell.diagnostics.export.failed'));
        });
    },
  });
  const visibleCommands = filterCommandsForRole(commands, role);

  if (serviceDown) {
    // COMPATIBILITY §6: blocking screen when the local service is unreachable
    // at startup — state it plainly and offer a retry.
    return (
      <div className="service-blocked" role="alert" data-testid="service-blocked">
        <h1>{t('shell.offline.blocked.title')}</h1>
        <p>{t('shell.offline.blocked.body')}</p>
        <button
          type="button"
          onClick={() => {
            void probeService().then((ok) => {
              if (ok) setOnline(true);
            });
          }}
        >
          {t('shell.offline.blocked.retry')}
        </button>
      </div>
    );
  }

  return (
    <ErrorBoundary scope="Workspace" resetKey={location.pathname}>
    <Routes>
      <Route path="/projects" element={<ProjectsPage />} />
      <Route path="/component-editor" element={<Suspense fallback={null}><ComponentEditorPage /></Suspense>} />
      <Route path="/series-manager" element={<Suspense fallback={null}><SeriesManagerPage /></Suspense>} />
      <Route path="/library-manager" element={<Suspense fallback={null}><LibraryManagerPage /></Suspense>} />
      <Route path="*" element={
        <ThreeViewerContext.Provider value={viewerRef}>
          {/* Dev/e2e aid (UI-FBK-06): throw inside the workspace route to
              exercise its error boundary without touching AppLayout. */}
          {crashRoute && <CrashRoutePanel />}
          <AppLayout
            titleBar={<TitleBar onRequestLeave={requestNavigate} />}
            statusBar={<StatusBar />}
            toolbar={<div className="modeling-bar">
              <MainToolbar
                selectedIds={selectedIds}
                canUndo={canUndo}
                canRedo={canRedo}
                onRefresh={refresh}
                onDelete={() => void deleteSelected().catch((err) => toast.error(err instanceof Error ? err.message : String(err)))}
                onCreated={() => { markDirty(); refresh(); reloadScene(); }}
                onImported={() => { markDirty(); refresh(); reloadScene(); }}
                onEditComponent={(componentId) => navigate(componentId ? `/component-editor?component=${componentId}` : '/component-editor')}
                selectedParentId={selectedIds.length === 1 ? selectedIds[0] : undefined}
                tree={tree}
              />
            </div>}
            leftPanel={<LeftDock />}
            rightPanel={<PanelSlot position="right" />}
            bottomPanel={<PanelSlot position="bottom" />}
            panelMode={panelMode}
            onTogglePanelMode={() => setPanelMode(panelMode === 'floating' ? 'docked' : 'floating')}
          >
            <div className="viewport-area">
              <div className="viewport-storey-control" title={t('shell.viewport.storey_view')}>
                <StoreyViewSelect />
              </div>
              {/* Fallback mirrors the viewer's application landmass so the
                  a11y shell contract (named regions) holds during the async
                  chunk load; PRF-01/06. */}
              <Suspense
                fallback={
                  <div
                    role="application"
                    aria-label="3D viewport"
                    className="viewport-loading"
                  >
                    <span role="status" aria-live="polite">{t('shell.viewport.viewport_loading')}</span>
                  </div>
                }
              >
              <ThreeViewer
                ref={viewerRef}
                selectedIds={selectedIds}
                reloadToken={reloadToken}
                transformMode={transformMode}
                visualMode={visualMode}
                section={section}
                measureMode={measureMode}
                onSelectionChanged={(ids) => {
                  setSelectedIds(ids);
                }}
                onChanged={() => { markDirty(); refresh(); reloadScene(); }}
                onPointerWorld={setCursorWorld}
                onStats={setFps}
                storeyName={storeyName}
              />
              </Suspense>
              {section.enabled && <SectionPanel section={section} onChange={setSection} />}
              <ViewCube3D viewer={viewerRef} />
              <div className="view-toolbar-vertical">
                <div className="transform-group" ref={transformRef}>
                  <button className={transformMode ? 'active' : ''} onClick={() => setTransformOpen((v) => !v)} title={transformMode === 'translate' ? 'Move (W)' : transformMode === 'rotate' ? 'Rotate (E)' : 'Transform'} aria-label={transformMode === 'translate' ? 'Move (W)' : transformMode === 'rotate' ? 'Rotate (E)' : 'Transform'}>
                    {transformMode === 'translate' ? <IcoMove /> : transformMode === 'rotate' ? <IcoRotate /> : <IcoMove />}
                  </button>
                  {transformOpen && (
                    <div className="transform-popover">
                      <button className={transformMode === 'translate' ? 'active' : ''} onClick={() => { setTransformMode(transformMode === 'translate' ? null : 'translate'); setTransformOpen(false); }} title={t('shell.viewport.move_w')}><IcoMove /></button>
                      <button className={transformMode === 'rotate' ? 'active' : ''} onClick={() => { setTransformMode(transformMode === 'rotate' ? null : 'rotate'); setTransformOpen(false); }} title={t('shell.viewport.rotate_e')}><IcoRotate /></button>
                    </div>
                  )}
                </div>
                <span className="separator" />
                <div className="transform-group" ref={visualRef}>
                  <button className={visualMode !== 'shaded' ? 'active' : ''} onClick={() => setVisualOpen((v) => !v)} title={{ shaded: 'Shaded', wireframe: 'Wireframe', 'hidden-line': 'Hidden Line', realistic: 'Realistic', 'x-ray': 'X-Ray' }[visualMode]}>
                    {{ shaded: <IcoShaded />, wireframe: <IcoWireframe />, 'hidden-line': <IcoHiddenLine />, realistic: <IcoRealistic />, 'x-ray': <IcoXray /> }[visualMode]}
                  </button>
                  {visualOpen && (
                    <div className="transform-popover">
                      <button className={visualMode === 'shaded' ? 'active' : ''} onClick={() => { setVisualMode('shaded'); setVisualOpen(false); }} title={t('shell.viewport.shaded')}><IcoShaded /></button>
                      <button className={visualMode === 'wireframe' ? 'active' : ''} onClick={() => { setVisualMode('wireframe'); setVisualOpen(false); }} title={t('shell.viewport.wireframe')}><IcoWireframe /></button>
                      <button className={visualMode === 'hidden-line' ? 'active' : ''} onClick={() => { setVisualMode('hidden-line'); setVisualOpen(false); }} title={t('shell.viewport.hidden_line')}><IcoHiddenLine /></button>
                      <button className={visualMode === 'realistic' ? 'active' : ''} onClick={() => { setVisualMode('realistic'); setVisualOpen(false); }} title={t('shell.viewport.realistic')}><IcoRealistic /></button>
                      <button className={visualMode === 'x-ray' ? 'active' : ''} onClick={() => { setVisualMode('x-ray'); setVisualOpen(false); }} title={t('shell.viewport.x_ray')}><IcoXray /></button>
                    </div>
                  )}
                </div>
                <span className="separator" />
                <button className={measureMode === 'distance' ? 'active' : ''} onClick={() => { setMeasureMode((prev) => prev === 'distance' ? 'none' : 'distance'); viewerRef.current?.clearMeasurements(); }} title={t('shell.viewport.measure_distance')}><IcoMeasureDist /></button>
                <button className={measureMode === 'angle' ? 'active' : ''} onClick={() => { setMeasureMode((prev) => prev === 'angle' ? 'none' : 'angle'); viewerRef.current?.clearMeasurements(); }} title={t('shell.viewport.measure_angle')}><IcoMeasureAngle /></button>
                <button className={measureMode === 'area' ? 'active' : ''} onClick={() => { setMeasureMode((prev) => prev === 'area' ? 'none' : 'area'); viewerRef.current?.clearMeasurements(); }} title={t('shell.viewport.measure_area_right_click_to_finish')}><IcoMeasureArea /></button>
                <span className="separator" />
                <button className={section.enabled ? 'active' : ''} onClick={() => setSection((v) => ({ ...v, enabled: !v.enabled }))} title={t('shell.viewport.section_cut')}><IcoSection /></button>
                <button onClick={() => viewerRef.current?.fit()} title="Fit view (F)"><IcoFit /></button>
                <button onClick={() => { viewerRef.current?.home(); }} title={t('shell.viewport.home_view_h')}><IcoHome /></button>
                <span className="separator" />
                <button className={!gridVisible ? 'active' : ''} onClick={() => { setGridVisible((v) => !v); viewerRef.current?.toggleGrid(); }} title={t('shell.viewport.toggle_grid_g')}><IcoGrid /></button>
                <button className={snapSettings.enabled ? 'active' : ''} onClick={() => setSnapSettings((prev) => ({ ...prev, enabled: !prev.enabled }))} title={t('shell.viewport.toggle_snap')}><IcoSnap /></button>
                <button className={isOrtho ? 'active' : ''} onClick={() => { setIsOrtho((v) => !v); viewerRef.current?.toggleOrtho(); }} title={t('shell.viewport.toggle_ortho_perspective_o')}><IcoOrtho /></button>
                <button className={transformSpace === 'local' ? 'active' : ''} onClick={() => { const next = transformSpace === 'world' ? 'local' : 'world'; setTransformSpace(next); viewerRef.current?.setTransformSpace(next); }} title={`Transform space: ${transformSpace} (X)`}><IcoLocal /></button>
              </div>
              <div className="hint" title={t('shell.viewport.w_move_e_rotate_f_fit_h_home_g_grid_o_ortho_x_ax')}>W/E transform · F fit · H home · G grid · O ortho · Del delete · Ctrl+drag box select</div>
            </div>
          </AppLayout>
        </ThreeViewerContext.Provider>
      } />
    </Routes>
    <LiveAnnouncer />
    <ToastContainer />
    <SecurityBanner />
    <ExternalChangeBanner />
    <DependencyBanner />
    {!online && (
      <div className="offline-banner" role="status" data-testid="offline-banner">
        {t('shell.offline.banner')}
      </div>
    )}
    <SettingsDialog
      open={settingsOpen !== null}
      initialTab={settingsOpen ?? 'general'}
      onClose={closeSettings}
    />
    <LeaveGuardDialog
      open={leaveTarget !== null}
      projectName={stats?.name || 'Untitled'}
      lastSavedAt={saveState.lastSavedAt}
      busy={leaveBusy}
      onSave={leaveSave}
      onDiscard={leaveDiscard}
      onCancel={() => { if (!leaveBusy) setLeaveTarget(null); }}
    />
    <CommandPalette commands={visibleCommands} />
    <ShortcutHelp open={helpOpen} commands={visibleCommands} onClose={() => setHelpOpen(false)} />
    </ErrorBoundary>
  );
}