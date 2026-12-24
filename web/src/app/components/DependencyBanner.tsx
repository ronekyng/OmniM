import { useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { useI18n } from '../../shared/i18n';
import { useAppStore } from '../store/appStore';
import type { DependencyReport } from '../../shared/types';
import { useDialogFocus } from './useDialogFocus';

/** DATA_INTEGRITY §2.4 (UI-DAT-09): the opening-time dependency report.
 *  Informational — it never blocks editing; "Continue read-only" dismisses it
 *  for the session and "Locate…" relinks a missing external series file. */
export function DependencyBanner() {
  const { t } = useI18n();
  const dependencies = useAppStore((s) => s.dependencies);
  const dismissed = useAppStore((s) => s.dependenciesDismissed);
  const dismiss = useAppStore((s) => s.dismissDependencies);
  const relinkSeries = useAppStore((s) => s.relinkSeries);

  const [locate, setLocate] = useState<DependencyReport['missing_external_files'][number] | null>(null);
  const [path, setPath] = useState('');
  const dialogRef = useRef<HTMLFormElement>(null);
  const inputRef = useRef<HTMLInputElement>(null);
  const close = () => setLocate(null);
  useDialogFocus(locate !== null, dialogRef, inputRef, close);

  if (!dependencies || dismissed) return null;

  return (
    <>
      <div className="dependency-banner" role="status" data-testid="dependency-banner">
        <div className="dependency-banner-body">
          <strong>{t('shell.deps.title')}</strong>
          {dependencies.missing_series.length > 0 && (
            <>
              <p>{t('shell.deps.missing_series', { count: dependencies.missing_series.length })}</p>
              <ul>
                {dependencies.missing_series.map((s) => (
                  <li key={s.id}>
                    {s.name} — {t('shell.deps.affected', { count: s.affected_objects })}
                  </li>
                ))}
              </ul>
            </>
          )}
          {dependencies.missing_component_defs.length > 0 && (
            <>
              <p>{t('shell.deps.missing_defs', { count: dependencies.missing_component_defs.length })}</p>
              <ul>
                {dependencies.missing_component_defs.map((d) => (
                  <li key={d.id}>
                    {d.name} — {t('shell.deps.affected', { count: d.affected_objects })}
                  </li>
                ))}
              </ul>
            </>
          )}
          {dependencies.missing_external_files.length > 0 && (
            <>
              <p>{t('shell.deps.missing_files', { count: dependencies.missing_external_files.length })}</p>
              <ul>
                {dependencies.missing_external_files.map((f) => (
                  <li key={f.series_id} data-testid="missing-external-file">
                    <span>{f.name} — <code>{f.path}</code></span>
                    <button
                      type="button"
                      onClick={() => {
                        setPath(f.path);
                        setLocate(f);
                      }}
                    >
                      {t('shell.deps.locate')}
                    </button>
                  </li>
                ))}
              </ul>
            </>
          )}
        </div>
        <button type="button" className="dependency-banner-dismiss" onClick={dismiss}>
          {t('shell.deps.continue_readonly')}
        </button>
      </div>

      {locate &&
        createPortal(
          <div className="confirm-overlay" role="presentation" onMouseDown={close}>
            <form
              ref={dialogRef}
              className="confirm-dialog"
              role="dialog"
              aria-modal="true"
              aria-labelledby="dependency-locate-title"
              onMouseDown={(event) => event.stopPropagation()}
              onSubmit={(event) => {
                event.preventDefault();
                const next = path.trim();
                if (!next) return;
                void relinkSeries(next).then((ok) => {
                  if (ok) setLocate(null);
                });
              }}
            >
              <h2 id="dependency-locate-title">{t('shell.deps.locate_title')}</h2>
              <p>{t('shell.deps.locate_hint')}</p>
              <input
                ref={inputRef}
                value={path}
                onChange={(event) => setPath(event.target.value)}
                aria-label={t('shell.deps.locate_title')}
              />
              <div className="confirm-actions">
                <button type="button" onClick={close}>
                  {t('shell.deps.cancel')}
                </button>
                <button type="submit" className="primary">
                  {t('shell.deps.locate_confirm')}
                </button>
              </div>
            </form>
          </div>,
          document.body,
        )}
    </>
  );
}
