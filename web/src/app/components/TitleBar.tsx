import { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { useNavigate } from 'react-router-dom';
import { useAppStore } from '../store/appStore';
import { saveLabelKey } from '../../shared/saveState';
import { useDialogFocus } from './useDialogFocus';
import { IcoInfo, IcoMoon, IcoSun, IcoTarget } from './Icons';
import { nextTheme } from '../../shared/theme';
import { useConnectivity } from '../../shared/connectivity';
import { api } from '../../shared/api';
import type { ProjectMeta, SnapshotMeta } from '../../shared/types';
import { notify } from '../../shared/toast';
import { useI18n, type Locale } from '../../shared/i18n';
import { roleAllows, useRole } from '../../shared/role';

/** Workspace title bar: project name, dirty mark, breadcrumb, explicit save.
 *  Contract: IA_SHELL §2.2, DATA_INTEGRITY §3. */
export function TitleBar({ onRequestLeave }: { onRequestLeave?: (to: string) => void } = {}) {
  const navigate = useNavigate();
  const stats = useAppStore((s) => s.stats);
  const saveState = useAppStore((s) => s.saveState);
  const saveProject = useAppStore((s) => s.saveProject);
  const openSettings = useAppStore((s) => s.openSettings);
  const online = useConnectivity((s) => s.online);
  const externalChange = useAppStore((s) => s.externalChange);
  const saveAsRequest = useAppStore((s) => s.saveAsRequest);
  const saveProjectAs = useAppStore((s) => s.saveProjectAs);
  const requestSaveAs = useAppStore((s) => s.requestSaveAs);
  const refresh = useAppStore((s) => s.refresh);
  const reloadScene = useAppStore((s) => s.reloadScene);
  const resetSaveState = useAppStore((s) => s.resetSaveState);
  const role = useRole((s) => s.role);
  const resetLayout = useAppStore((s) => s.resetLayout);
  const theme = useAppStore((s) => s.theme);
  const setTheme = useAppStore((s) => s.setTheme);
  const { t, locale, setLocale } = useI18n();
  const transformMode = useAppStore((s) => s.transformMode);
  const creationPhase = useAppStore((s) => s.creationPhase);
  const creationObjectType = useAppStore((s) => s.creationObjectType);
  const [saveAsOpen, setSaveAsOpen] = useState(false);
  const [path, setPath] = useState('project.omnim');
  // Project settings (DATA_INTEGRITY §2.3, UI-DAT-07)
  const [metaOpen, setMetaOpen] = useState(false);
  const [meta, setMeta] = useState<ProjectMeta | null>(null);
  const [metaSaving, setMetaSaving] = useState(false);
  // DATA_INTEGRITY §7 (UI-DAT-10): project-settings snapshot list.
  const [snapshots, setSnapshots] = useState<SnapshotMeta[]>([]);
  const [restoreTarget, setRestoreTarget] = useState<SnapshotMeta | null>(null);
  const [restoring, setRestoring] = useState(false);
  const restoreDialogRef = useRef<HTMLDivElement | null>(null);
  useDialogFocus(restoreTarget !== null, restoreDialogRef, undefined, () => setRestoreTarget(null));
  const saveAsDialogRef = useRef<HTMLFormElement | null>(null);
  const saveAsInputRef = useRef<HTMLInputElement | null>(null);
  useDialogFocus(saveAsOpen, saveAsDialogRef, saveAsInputRef, () => setSaveAsOpen(false));

  const name = stats?.name || 'Untitled';
  const dirty = saveState.status !== 'clean';
  const tool = creationPhase !== 'idle'
    ? `${t('shell.breadcrumb.create')} ${creationObjectType ?? ''}`.trim()
    : transformMode
      ? t('shell.breadcrumb.transform')
      : t('shell.breadcrumb.modeling');

  useEffect(() => {
    document.title = `${dirty ? '• ' : ''}${name} ${t('shell.titlebar.doc_prefix')}`;
  }, [dirty, name]);

  // DATA_INTEGRITY §6 (UI-DAT-08): the banner's Save-as recovery opens this
  // dialog through a store counter.
  useEffect(() => {
    if (saveAsRequest > 0) setSaveAsOpen(true);
  }, [saveAsRequest]);

  const openProjects = () => {
    // DATA_INTEGRITY §3.3: the shared three-way guard owns the dialog.
    if (onRequestLeave) onRequestLeave('/projects');
    else navigate('/projects');
  };

  const openMeta = async () => {
    setMetaOpen(true);
    try {
      const [nextMeta, nextSnapshots] = await Promise.all([api.projectMeta(), api.listSnapshots()]);
      setMeta(nextMeta);
      setSnapshots(nextSnapshots);
    } catch (e) {
      notify.error(e instanceof Error ? e.message : String(e));
    }
  };

  const restoreSnapshot = async () => {
    if (!restoreTarget) return;
    setRestoring(true);
    try {
      await api.restoreSnapshot(restoreTarget.id);
      setRestoreTarget(null);
      setMetaOpen(false);
      setMeta(null);
      resetSaveState();
      await refresh();
      reloadScene();
      notify.success(t('shell.snapshots.restored'));
    } catch (e) {
      notify.error(t('shell.snapshots.restore_failed'), {
        details: e instanceof Error ? e.message : String(e),
      });
    } finally {
      setRestoring(false);
    }
  };

  const saveMeta = async () => {
    if (!meta) return;
    setMetaSaving(true);
    try {
      const saved = await api.updateProjectMeta({
        name: meta.name,
        description: meta.description,
        author: meta.author,
        unit_system: meta.unit_system,
      });
      setMeta(saved);
      notify.success(t('shell.toast.settings_saved'));
      useAppStore.getState().refresh();
      useAppStore.getState().markDirty();
      setMetaOpen(false);
    } catch (e) {
      notify.error(e instanceof Error ? e.message : String(e));
    }
    setMetaSaving(false);
  };

  return (
    <div className="title-bar" data-help="shell.help_context.title_bar">
      <h1 className="sr-only" data-page-heading>{name}{t('shell.titlebar.workspace_suffix')}</h1>
      <button type="button" className="title-project" title={t('shell.titlebar.back_to_projects')} onClick={() => void openProjects()}>
        {dirty && <span className="dirty-dot" aria-label={t('shell.titlebar.dirty_hint')} />}
        <strong>{name}</strong>
      </button>
      <nav className="breadcrumb" aria-label={t('shell.crumb.breadcrumb')}>
        <span>{t('shell.breadcrumb.workspace')}</span>
        <span className="breadcrumb-sep">/</span>
        <span aria-current="page">{tool}</span>
      </nav>
      <span className={`save-indicator status-${saveState.status}`} title={saveState.error ?? undefined}>
        {(() => {
          const { key } = saveLabelKey(saveState);
          if (saveState.status === 'clean') return '';
          return t(key);
        })()}
      </span>
      <div className="title-actions">
        {/* I18N §3: instant switch, no reload, `<html lang>` sync. Languages are named in their own language. */}
        <select
          className="lang-switch"
          value={locale}
          onChange={(e) => setLocale(e.target.value as Locale)}
          aria-label={t('shell.language.switcher')}
          title={t('shell.language.switcher')}
        >
          <option value="zh-CN">中文</option>
          <option value="en-US">English</option>
        </select>
        <button
          type="button"
          onClick={() => setTheme(nextTheme(theme))}
          title={
            theme === 'dark'
              ? t('shell.theme.switch_to_light')
              : theme === 'light'
                ? t('shell.theme.switch_to_high_contrast')
                : t('shell.theme.switch_to_dark')
          }
          aria-label={
            theme === 'dark'
              ? t('shell.theme.switch_to_light')
              : theme === 'light'
                ? t('shell.theme.switch_to_high_contrast')
                : t('shell.theme.switch_to_dark')
          }
          data-theme-current={theme}
        >
          {theme === 'dark' ? <IcoSun /> : theme === 'light' ? <IcoMoon /> : <IcoTarget />}
        </button>
        {roleAllows(role, 'modeler') && (
          <>
            <button type="button" onClick={() => void saveProject()} disabled={saveState.status === 'saving' || !online || externalChange !== null} title={!online ? t('shell.offline.save_disabled') : t('shell.action.save_shortcut')}>
              {t('shell.action.save')}
            </button>
            <button type="button" onClick={() => setSaveAsOpen(true)} disabled={!online}>{t('shell.action.save_as')}</button>
          </>
        )}
        <button
          type="button"
          onClick={() => openSettings('general')}
          title={t('shell.settings.button')}
          aria-label={t('shell.settings.button')}
          data-testid="open-settings"
        >
          <IcoInfo />
        </button>
        <span className="title-sep" />
        {roleAllows(role, 'admin') && (
          <button type="button" onClick={() => void openMeta()}>{t('shell.meta.button')}</button>
        )}
        <button type="button" onClick={resetLayout} title={t('shell.action.reset_layout')}>{t('shell.action.reset_layout')}</button>
      </div>

      {saveAsOpen &&
        createPortal(
          <div className="confirm-overlay" role="presentation" onMouseDown={() => setSaveAsOpen(false)}>
            <form
              ref={saveAsDialogRef}
              className="confirm-dialog"
              role="dialog"
              aria-modal="true"
              aria-labelledby="save-as-title"
              onMouseDown={(e) => e.stopPropagation()}
              onSubmit={(event) => {
                event.preventDefault();
                void saveProjectAs(path).then((ok) => { if (ok) setSaveAsOpen(false); });
              }}
            >
              <h2 id="save-as-title">{t('shell.saveas.title')}</h2>
              <p>{t('shell.saveas.hint')}<code>.omnim</code>{t('shell.saveas.hint_ext')}</p>
              <input
                ref={saveAsInputRef}
                value={path}
                onChange={(e) => setPath(e.target.value)}
                aria-label={t('shell.saveas.path_label')}
              />
              <div className="confirm-actions">
                <button type="button" onClick={() => setSaveAsOpen(false)}>{t('shell.saveas.cancel')}</button>
                <button type="submit" className="primary" disabled={!path.trim()}>{t('shell.action.save')}</button>
              </div>
            </form>
          </div>,
          document.body,
        )}

      {metaOpen &&
        createPortal(
          <div className="confirm-overlay" role="presentation" onMouseDown={() => setMetaOpen(false)}>
            <form
              className="confirm-dialog"
              role="dialog"
              aria-modal="true"
              aria-labelledby="meta-title"
              onMouseDown={(e) => e.stopPropagation()}
              onSubmit={(event) => {
                event.preventDefault();
                void saveMeta();
              }}
            >
              <h2 id="meta-title">{t('shell.meta.title')}</h2>
              {meta && (
                <>
                  <div className="form-actions meta-grid">
                    <label>{t('shell.meta.name')}<input value={meta.name} onChange={(e) => setMeta({ ...meta, name: e.target.value })} aria-label={t('shell.meta.name')} /></label>
                    <label>{t('shell.meta.description')}<textarea rows={2} value={meta.description} onChange={(e) => setMeta({ ...meta, description: e.target.value })} aria-label={t('shell.meta.description')} /></label>
                    <label>{t('shell.meta.author')}<input value={meta.author} onChange={(e) => setMeta({ ...meta, author: e.target.value })} aria-label={t('shell.meta.author')} /></label>
                    <label>{t('shell.meta.units')}
                      <select value={meta.unit_system} onChange={(e) => setMeta({ ...meta, unit_system: e.target.value })} aria-label={t('shell.meta.units')}>
                        <option value="metric">metric (m)</option>
                        <option value="imperial">imperial</option>
                      </select>
                    </label>
                  </div>
                  <p className="hint">{t('shell.meta.readonly')}</p>
                  <div className="meta-snapshots">
                    <h3>{t('shell.snapshots.title')}</h3>
                    {snapshots.length === 0 ? (
                      <p className="hint">{t('shell.snapshots.empty')}</p>
                    ) : (
                      <ul>
                        {snapshots.map((snapshot) => (
                          <li key={snapshot.id} data-testid="snapshot-item">
                            <span>
                              <strong>{snapshot.label}</strong> —{' '}
                              {t('shell.snapshots.objects', { count: snapshot.object_count })} —{' '}
                              {new Date(snapshot.created_at * 1000).toLocaleString()}
                            </span>
                            <code>{snapshot.command_id}</code>
                            <button type="button" onClick={() => setRestoreTarget(snapshot)}>
                              {t('shell.snapshots.restore')}
                            </button>
                          </li>
                        ))}
                      </ul>
                    )}
                  </div>
                </>
              )}
              <div className="confirm-actions">
                <button type="button" onClick={() => { setMetaOpen(false); setMeta(null); }}>{t('shell.saveas.cancel')}</button>
                <button type="submit" className="primary" disabled={metaSaving}>{t('shell.action.save')}</button>
              </div>
            </form>
          </div>,
          document.body,
        )}

      {restoreTarget &&
        createPortal(
          <div
            className="confirm-overlay"
            role="presentation"
            onMouseDown={() => setRestoreTarget(null)}
          >
            <div
              ref={restoreDialogRef}
              className="confirm-dialog"
              role="dialog"
              aria-modal="true"
              aria-labelledby="snapshot-restore-title"
              onMouseDown={(event) => event.stopPropagation()}
            >
              <h2 id="snapshot-restore-title">{t('shell.snapshots.restore_title')}</h2>
              <p>{t('shell.snapshots.restore_hint')}</p>
              <p className="hint">
                {restoreTarget.label} —{' '}
                {t('shell.snapshots.objects', { count: restoreTarget.object_count })} —{' '}
                {new Date(restoreTarget.created_at * 1000).toLocaleString()}
              </p>
              <div className="confirm-actions">
                <button type="button" onClick={() => setRestoreTarget(null)}>
                  {t('shell.saveas.cancel')}
                </button>
                <button
                  type="button"
                  onClick={() => {
                    setRestoreTarget(null);
                    requestSaveAs();
                  }}
                >
                  {t('shell.snapshots.save_as_first')}
                </button>
                <button
                  type="button"
                  className="primary"
                  disabled={restoring}
                  onClick={() => void restoreSnapshot()}
                >
                  {t('shell.snapshots.confirm')}
                </button>
              </div>
            </div>
          </div>,
          document.body,
        )}
    </div>
  );
}
