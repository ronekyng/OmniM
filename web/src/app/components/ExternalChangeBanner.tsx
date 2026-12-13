import { useI18n } from '../../shared/i18n';
import { useAppStore } from '../store/appStore';
import { notify } from '../../shared/toast';

/** DATA_INTEGRITY §6 (UI-DAT-08): a read-only banner when the project file
 *  changed (or vanished) outside the app — with reload and save-as recovery. */
export function ExternalChangeBanner() {
  const { t } = useI18n();
  const externalChange = useAppStore((s) => s.externalChange);
  const reloadFromDisk = useAppStore((s) => s.reloadFromDisk);
  const requestSaveAs = useAppStore((s) => s.requestSaveAs);

  if (!externalChange) return null;

  return (
    <div className="external-change-banner" role="alert" data-testid="external-change-banner">
      <span>{externalChange.missing ? t('shell.external.missing') : t('shell.external.banner')}</span>
      {!externalChange.missing && (
        <button
          type="button"
          onClick={() => {
            void reloadFromDisk().then((ok) => {
              if (ok) notify.success(t('shell.external.reloaded'));
            });
          }}
        >
          {t('shell.external.reload')}
        </button>
      )}
      <button type="button" onClick={requestSaveAs}>
        {t('shell.external.save_as')}
      </button>
    </div>
  );
}
