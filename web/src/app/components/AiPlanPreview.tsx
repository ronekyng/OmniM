import { useI18n } from '../../shared/i18n';
import type { AmirPlan, AmirRisk } from '../../shared/types';

export type AiPlanState = 'pending' | 'applied' | 'discarded' | 'error';

const RISK_KEYS: Record<AmirRisk, string> = {
  low: 'ai.plan.risk.low',
  medium: 'ai.plan.risk.medium',
  high: 'ai.plan.risk.high',
};

const ISSUE_KEYS: Record<string, string> = {
  not_found: 'ai.plan.issue.not_found',
  empty_name: 'ai.plan.issue.empty_name',
  invalid_type: 'ai.plan.issue.invalid_type',
  out_of_range: 'ai.plan.issue.out_of_range',
  permission_denied: 'ai.plan.issue.permission_denied',
  duplicate: 'ai.plan.issue.duplicate',
  unsupported_intent: 'ai.plan.issue.unsupported_intent',
  malformed_command: 'ai.plan.issue.malformed_command',
  validation_failed: 'ai.plan.issue.validation_failed',
};

const REPAIR_KEYS: Record<string, string> = {
  selected_ref: 'ai.plan.repair.selected_ref',
  name_match: 'ai.plan.repair.name_match',
};

const AGENT_KEYS: Record<string, string> = {
  building: 'ai.plan.agent.building',
  civil: 'ai.plan.agent.civil',
  plant: 'ai.plan.agent.plant',
  mechanical: 'ai.plan.agent.mechanical',
  general: 'ai.plan.agent.general',
};

type Props = {
  plan: AmirPlan;
  state: AiPlanState;
  error?: string | null;
  applying?: boolean;
  onApply?: () => void;
  onDiscard?: () => void;
};

export function AiPlanPreview({ plan, state, error, applying, onApply, onDiscard }: Props) {
  const { t } = useI18n();
  const percent = Math.round(plan.confidence * 100);
  const lowConfidence = plan.confidence < 0.8;
  const multiStep = plan.steps.length > 1;

  return (
    <div className={`ai-plan risk-${plan.risk}`} data-testid="ai-plan">
      <div className="ai-plan-header">
        <span className="ai-plan-title">{t('ai.plan.title', { count: plan.steps.length })}</span>
        <span className={`ai-plan-badge risk-${plan.risk}`}>{t(RISK_KEYS[plan.risk] as never)}</span>
        <span className="ai-plan-confidence">{t('ai.plan.confidence', { percent })}</span>
      </div>
      <p className="ai-plan-note">{t('ai.plan.review_note')}</p>

      {plan.warnings.length > 0 && (
        <div className="ai-plan-warnings">
          <div className="ai-plan-warnings-title">{t('ai.plan.warnings')}</div>
          <ul>
            {plan.warnings.map((warning, i) => (
              <li key={`warning-${i}`}>{warning}</li>
            ))}
          </ul>
        </div>
      )}

      {lowConfidence && (
        <div className="ai-plan-warning" role="note">{t('ai.plan.low_confidence_warning')}</div>
      )}
      {plan.risk === 'high' && (
        <div className="ai-plan-warning" role="note">{t('ai.plan.high_risk_warning')}</div>
      )}
      {multiStep && (
        <div className="ai-plan-warning" role="note">{t('ai.plan.multi_step_warning')}</div>
      )}

      {plan.repairs.length > 0 && (
        <div className="ai-plan-repairs" role="note">
          <div className="ai-plan-repairs-title">
            {t('ai.plan.repairs', { count: plan.repairs.length })}
          </div>
          <ul>
            {plan.repairs.map((repair, i) => (
              <li key={`repair-${i}`} className="ai-plan-repair">
                <span>{t((REPAIR_KEYS[repair.reason] ?? 'ai.plan.repair.generic') as never)}</span>
                <code className="ai-plan-repair-detail">
                  {`step ${repair.step}: ${repair.field}: ${repair.from} → ${repair.to}`}
                </code>
              </li>
            ))}
          </ul>
        </div>
      )}

      {plan.sources.length > 0 && (
        <details className="ai-plan-sources">
          <summary>{t('ai.plan.sources', { count: plan.sources.length })}</summary>
          <p className="ai-plan-sources-note">{t('ai.plan.sources_note')}</p>
          <ul>
            {plan.sources.map((source, i) => (
              <li key={`${source.id}-${i}`} className="ai-plan-source">
                <div className="ai-plan-source-head">
                  <code className="ai-plan-source-id">{source.id}</code>
                  <span className="ai-plan-source-title">{source.title}</span>
                </div>
                <p className="ai-plan-source-snippet">{source.snippet}</p>
                <code className="ai-plan-source-path">{source.source}</code>
              </li>
            ))}
          </ul>
        </details>
      )}

      <ol className="ai-plan-steps">
        {plan.steps.map((step) => {
          const stepPercent = Math.round(step.confidence * 100);
          const agentKey = AGENT_KEYS[step.agent];
          const agentLabel = agentKey ? t(agentKey as never) : step.agent;
          return (
            <li key={step.index} className={`ai-plan-step risk-${step.risk}`}>
              <div className="ai-plan-step-head">
                <span className="ai-plan-step-summary">{step.summary}</span>
                <span className="ai-plan-step-meta">
                  <span className="ai-plan-agent">
                    {t('ai.plan.agent', { agent: agentLabel })}
                  </span>
                  <span className={`ai-plan-badge risk-${step.risk}`}>
                    {t(RISK_KEYS[step.risk] as never)}
                  </span>
                  <span>{t('ai.plan.step_confidence', { percent: stepPercent })}</span>
                </span>
              </div>
              {step.explanation && <p className="ai-plan-explanation">{step.explanation}</p>}
              {step.issues.length > 0 && (
                <div className="ai-plan-issues" role="alert">
                  <div className="ai-plan-issues-title">{t('ai.plan.issues')}</div>
                  <ul>
                    {step.issues.map((issue, i) => (
                      <li key={`${issue.code}-${i}`} className="ai-plan-issue">
                        <span>{t((ISSUE_KEYS[issue.code] ?? 'ai.plan.issue.generic') as never)}</span>
                        <code className="ai-plan-issue-raw">{issue.message}</code>
                      </li>
                    ))}
                  </ul>
                </div>
              )}
              {step.commands.length > 0 && (
                <details className="ai-plan-commands">
                  <summary>{t('ai.plan.show_commands', { count: step.commands.length })}</summary>
                  <pre className="aichat-cmd-json">{JSON.stringify(step.commands, null, 2)}</pre>
                </details>
              )}
            </li>
          );
        })}
      </ol>

      <div className="ai-plan-actions">
        {state === 'pending' && onApply && (
          <button
            type="button"
            className="ai-plan-apply"
            onClick={onApply}
            disabled={!plan.can_apply || applying}
          >
            {applying ? t('ai.plan.applying') : t('ai.plan.apply')}
          </button>
        )}
        {state === 'pending' && onDiscard && (
          <button type="button" className="ai-plan-discard" onClick={onDiscard} disabled={applying}>
            {t('ai.plan.discard')}
          </button>
        )}
        {state === 'applied' && (
          <div className="ai-plan-status" role="status">{t('ai.plan.applied')}</div>
        )}
        {state === 'discarded' && (
          <div className="ai-plan-status">{t('ai.plan.discarded')}</div>
        )}
        {state === 'error' && (
          <div className="ai-plan-status ai-plan-error" role="alert">
            {t('ai.plan.failed', { message: error ?? '' })}
          </div>
        )}
      </div>
    </div>
  );
}
