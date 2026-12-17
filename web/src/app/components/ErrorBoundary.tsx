import { Component, createRef, type ErrorInfo, type ReactNode } from 'react';
import { t } from '../../shared/i18n';
import { announce } from '../../shared/announcer';

type Props = {
  children: ReactNode;
  /** Short label shown in the fallback ("Properties", "Workspace", ...). */
  scope?: string;
  /** Changing this value clears a caught error (route/panel reset). */
  resetKey?: unknown;
  /** Optional retry hook; when omitted only local state resets. */
  onRetry?: () => void;
};

type State = { error: Error | null; info: string | null };

/** Route- and panel-scoped error boundary (UI-FBK-06).
 *
 *  A panel exception renders in place with the shell chrome intact; a route
 *  exception offers a reload. Nothing here ever blanks the whole application.
 */
export class ErrorBoundary extends Component<Props, State> {
  state: State = { error: null, info: null };
  private headingRef = createRef<HTMLHeadingElement>();

  static getDerivedStateFromError(error: Error): Partial<State> {
    return { error };
  }

  componentDidCatch(error: Error, info: ErrorInfo) {
    this.setState({ info: info.componentStack ?? null });
    console.error(`[${this.props.scope ?? 'ui'}] uncaught render error`, error, info);
    // A11Y §9 (UI-A11Y-08): error boundaries announce assertively.
    announce(
      t('a11y.announce.panel_failed', { recovery: t('a11y.announce.panel_recovery') }),
      'assertive',
    );
    // A11Y §4: the fallback heading announces and receives focus after commit.
    setTimeout(() => this.headingRef.current?.focus(), 0);
  }

  componentDidUpdate(prevProps: Props) {
    if (prevProps.resetKey !== this.props.resetKey && this.state.error) {
      this.setState({ error: null, info: null });
    }
  }

  private retry = () => {
    this.props.onRetry?.();
    this.setState({ error: null, info: null });
  };

  render() {
    const { error, info } = this.state;
    if (!error) return this.props.children;
    const scope = this.props.scope ?? 'This panel';
    return (
      <div className="error-boundary" role="alert">
        <h3 ref={this.headingRef} tabIndex={-1}>{scope} {t('shell.error.crashed')}</h3>
        <p>{t('shell.error.still_usable')}</p>
        <p className="error-boundary-code">
          {error.name}: {error.message}
        </p>
        <div className="confirm-actions">
          <button type="button" onClick={this.retry}>
            {t('shell.error.retry')}
          </button>
          <button type="button" onClick={() => window.location.reload()}>
            {t('shell.error.reload')}
          </button>
        </div>
        {info && (
          <details>
            <summary>{t('shell.error.details')}</summary>
            <pre>{info}</pre>
          </details>
        )}
      </div>
    );
  }
}
