import { useEffect, useState } from 'react';
import { useI18n } from '../../shared/i18n';

/** SECURITY_PRIVACY §2 (UI-SEC-01): the first-launch banner states that the
 *  local service is unauthenticated. It is dismissible while the service is
 *  loopback-bound; a non-loopback binding keeps a permanent warning. */

const ACK_KEY = 'omnim.security.ack';

type SystemInfo = { loopback?: boolean } | null;

let cached: SystemInfo = null;

export function SecurityBanner() {
  const { t } = useI18n();
  const [system, setSystem] = useState<SystemInfo>(cached);
  const [acked, setAcked] = useState(() => {
    try {
      return localStorage.getItem(ACK_KEY) === '1';
    } catch {
      return false;
    }
  });

  useEffect(() => {
    if (cached) return;
    void fetch('/api/system')
      .then((res) => (res.ok ? (res.json() as Promise<{ loopback: boolean }>) : null))
      .then((info) => {
        cached = info;
        setSystem(info);
      })
      .catch(() => setSystem(null));
  }, []);

  if (!system) return null;
  const exposed = system.loopback === false;
  if (!exposed && acked) return null;

  const dismiss = () => {
    try {
      localStorage.setItem(ACK_KEY, '1');
    } catch { /* private mode: banner returns next launch */ }
    setAcked(true);
  };

  return (
    <div className={`security-banner${exposed ? ' exposed' : ''}`} role="status" data-testid="security-banner">
      <span>{exposed ? t('shell.security_banner.exposed') : t('shell.security_banner.local')}</span>
      {exposed ? null : (
        <button type="button" onClick={dismiss}>{t('shell.security_banner.dismiss')}</button>
      )}
    </div>
  );
}
