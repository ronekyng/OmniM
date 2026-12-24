import type { Toast } from '../../shared/toast';
import { useToast } from '../../shared/toast';
import { IcoClose } from './Icons';
import { useI18n } from '../../shared/i18n';

/** Feedback container (FEEDBACK_ERRORS §8 / UI-FBK-07·08):
 *  bottom-right above the status bar, ≤3 visible with an overflow count,
 *  320–420 px, dismissible, errors persist. */
export function ToastContainer() {
  const { t } = useI18n();
  const { removeToast, toasts } = useToast();

  if (toasts.length === 0) return null;

  const visible = toasts.slice(-3);
  const overflow = Math.max(0, toasts.length - 3);

  return (
    <div className="toast-container" role="status" aria-live="polite" aria-atomic="false" aria-label={t('shell.toast.notifications')}>
      {overflow > 0 && <div className="toast-more">+{overflow} more</div>}
      {visible.map((toast: Toast) => {
        return (
          <div key={toast.id} className={`toast-item ${toast.type}`}>
            <span className={`toast-dot ${toast.type}`} />
            <div className="toast-body">
              <span className="toast-message">{toast.message}</span>
              {toast.error?.reason && (
                <span className="toast-reason">{toast.error.reason}</span>
              )}
              {toast.error?.recovery && (
                <span className="toast-recovery">{toast.error.recovery}</span>
              )}
              {toast.error?.code && (
                <details className="toast-details">
                  <summary>
                    <code>{toast.error.code}</code>
                  </summary>
                  <pre>{toast.error.details ?? toast.error.code}</pre>
                  <button
                    type="button"
                    className="toast-copy"
                    onClick={() => {
                      const text = [toast.error?.code, toast.error?.details].filter(Boolean).join(' · ');
                      void navigator.clipboard.writeText(text);
                    }}
                  >
                    {t('shell.error.copy_details')}
                  </button>
                </details>
              )}
            </div>
            <button
              type="button"
              className="toast-close"
              onClick={() => removeToast(toast.id)}
              aria-label={t('shell.toast.dismiss')}
            >
              <IcoClose />
            </button>
          </div>
        );
      })}
    </div>
  );
}
