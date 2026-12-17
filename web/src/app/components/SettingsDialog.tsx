import { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { useDialogFocus } from './useDialogFocus';
import { useAppStore } from '../store/appStore';
import { useI18n, type Locale } from '../../shared/i18n';
import { APP_VERSION, BUILD_HASH, downloadDiagnostics } from '../../shared/diagnostics';
import { detectGpuCapabilities } from '../../shared/gpuCapabilities';
import { detect3dMouse } from '../../shared/inputDevices';
import { getConsent, setConsent, type Consent } from '../../shared/telemetry';
import type { Theme } from '../../shared/theme';
import { notify } from '../../shared/toast';
import { roleAllows, useRole } from '../../shared/role';

/** SECURITY_PRIVACY §2 (UI-SEC-01) + TELEMETRY §7 (UI-TLM-06): one settings
 *  surface with General / Security / About tabs. The Security tab states the
 *  unauthenticated local binding and offers a diagnostics summary copy; the
 *  About tab carries versions, GPU, license and the release-notes link. */

type Tab = 'general' | 'security' | 'about';

type SystemInfo = {
  version: string;
  host: string;
  port: number;
  loopback: boolean;
  auth: string;
  data_dir: string;
};

export function SettingsDialog({
  open,
  initialTab = 'general',
  onClose,
}: {
  open: boolean;
  initialTab?: Tab;
  onClose: () => void;
}) {
  const { t, locale, setLocale } = useI18n();
  const role = useRole((s) => s.role);
  const theme = useAppStore((s) => s.theme);
  const setTheme = useAppStore((s) => s.setTheme);
  const [tab, setTab] = useState<Tab>(initialTab);
  const [system, setSystem] = useState<SystemInfo | null>(null);
  const [has3dMouse, setHas3dMouse] = useState(false);
  const [consent, setConsentState] = useState<Consent>(() => getConsent());
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const firstRef = useRef<HTMLButtonElement | null>(null);
  useDialogFocus(open, dialogRef, firstRef, onClose);
  useEffect(() => {
    if (open) setTab(initialTab);
  }, [open, initialTab]);
  useEffect(() => {
    if (!open) return;
    let cancelled = false;
    void detect3dMouse().then((found) => {
      if (!cancelled) setHas3dMouse(found);
    });
    return () => {
      cancelled = true;
    };
  }, [open]);

  // Load the local service facts when the dialog opens (UI-SEC-01 rows 2–3).
  if (open && system === null) {
    void fetch('/api/system')
      .then((res) => (res.ok ? (res.json() as Promise<SystemInfo>) : null))
      .then((info) => setSystem(info))
      .catch(() => setSystem(null));
  }

  if (!open) return null;

  const copySummary = () => {
    const summary = {
      app: { version: APP_VERSION, build: BUILD_HASH },
      server: system,
      locale,
      theme,
      userAgent: navigator.userAgent,
    };
    void navigator.clipboard
      .writeText(JSON.stringify(summary, null, 2))
      .then(() => notify.success(t('shell.settings.security.copied')))
      .catch(() => notify.error(t('shell.settings.security.copy_failed')));
  };

  return createPortal(
    <div className="confirm-overlay" role="presentation" onMouseDown={onClose}>
      <div
        ref={dialogRef}
        className="settings-dialog"
        role="dialog"
        aria-modal="true"
        aria-label={t('shell.settings.title')}
        onMouseDown={(e) => e.stopPropagation()}
      >
        <div className="settings-tabs" role="tablist" aria-label={t('shell.settings.title')}>
          {(['general', 'security', 'about'] as const).map((id) => (
            <button
              key={id}
              ref={id === 'general' ? firstRef : undefined}
              role="tab"
              aria-selected={tab === id}
              className={tab === id ? 'active' : ''}
              onClick={() => setTab(id)}
            >
              {t(`shell.settings.tab.${id}` as never)}
            </button>
          ))}
        </div>

        {tab === 'general' && (
          <div role="tabpanel" className="settings-panel">
            <label className="settings-row">
              <span>{t('shell.settings.theme')}</span>
              <select
                value={theme}
                onChange={(e) => setTheme(e.target.value as Theme)}
                aria-label={t('shell.settings.theme')}
              >
                <option value="dark">{t('shell.settings.theme.dark')}</option>
                <option value="light">{t('shell.settings.theme.light')}</option>
                <option value="high-contrast">{t('shell.settings.theme.high_contrast')}</option>
              </select>
            </label>
            <div className="settings-row settings-telemetry">
              <div>
                <span>{t('shell.settings.telemetry.title')}</span>
                <p className="settings-note">{t('shell.settings.telemetry.body')}</p>
              </div>
              <select
                value={consent ?? 'undecided'}
                onChange={(e) => {
                  const next = e.target.value;
                  if (next === 'undecided') return;
                  setConsent(next as Exclude<Consent, null>);
                  setConsentState(next as Exclude<Consent, null>);
                }}
                aria-label={t('shell.settings.telemetry.title')}
              >
                <option value="undecided">{t('shell.settings.telemetry.undecided')}</option>
                <option value="granted">{t('shell.settings.telemetry.allow')}</option>
                <option value="denied">{t('shell.settings.telemetry.deny')}</option>
              </select>
            </div>
            <label className="settings-row">
              <span>{t('shell.settings.language')}</span>
              <select
                value={locale}
                onChange={(e) => setLocale(e.target.value as Locale)}
                aria-label={t('shell.settings.language')}
              >
                <option value="zh-CN">中文</option>
                <option value="en-US">English</option>
              </select>
            </label>
          </div>
        )}

        {tab === 'security' && (
          <div role="tabpanel" className="settings-panel">
            <p className="settings-warning">{t('shell.settings.security.notice')}</p>
            <dl className="settings-facts">
              <dt>{t('shell.settings.security.bind')}</dt>
              <dd>{system ? `${system.host}:${system.port}` : '—'}</dd>
              <dt>{t('shell.settings.security.auth')}</dt>
              <dd>{t('shell.settings.security.auth_none')}</dd>
              <dt>{t('shell.settings.security.data_dir')}</dt>
              <dd className="settings-path">{system?.data_dir ?? '—'}</dd>
            </dl>
            <div className="settings-actions">
              <button type="button" onClick={copySummary}>{t('shell.settings.security.copy')}</button>
              {roleAllows(role, 'admin') && (
                <button type="button" onClick={() => void downloadDiagnostics()}>
                  {t('shell.diagnostics.export.action')}
                </button>
              )}
            </div>
          </div>
        )}

        {tab === 'about' && (
          <div role="tabpanel" className="settings-panel">
            <dl className="settings-facts">
              <dt>{t('shell.settings.about.app_version')}</dt>
              <dd>{APP_VERSION} ({BUILD_HASH})</dd>
              <dt>{t('shell.settings.about.server_version')}</dt>
              <dd>{system?.version ?? '—'}</dd>
              <dt>{t('shell.settings.about.gpu')}</dt>
              <dd className="settings-path">{detectGpuCapabilities().renderer}</dd>
              <dt>{t('shell.settings.security.bind')}</dt>
              <dd>{system ? `${system.host}:${system.port}` : '—'}</dd>
              <dt>{t('shell.settings.security.auth')}</dt>
              <dd>{t('shell.settings.security.auth_none')}</dd>
              <dt>{t('shell.settings.security.data_dir')}</dt>
              <dd className="settings-path">{system?.data_dir ?? '—'}</dd>
              <dt>{t('shell.settings.about.3d_mouse')}</dt>
              <dd data-testid="3d-mouse-policy">
                {has3dMouse ? t('shell.settings.about.3d_mouse_detected') : t('shell.settings.about.3d_mouse_none')}
              </dd>
              <dt>{t('shell.settings.about.license')}</dt>
              <dd>AGPL-3.0</dd>
            </dl>
            <div className="settings-actions">
              <a
                href="/api/changelog"
                target="_blank"
                rel="noopener noreferrer"
                className="settings-link"
              >
                {t('shell.settings.about.release_notes')}
              </a>
              {roleAllows(role, 'admin') && (
                <button type="button" onClick={() => void downloadDiagnostics()}>
                  {t('shell.diagnostics.export.action')}
                </button>
              )}
            </div>
          </div>
        )}

        <div className="confirm-actions">
          <button type="button" onClick={onClose}>{t('shell.settings.close')}</button>
        </div>
      </div>
    </div>,
    document.body,
  );
}
