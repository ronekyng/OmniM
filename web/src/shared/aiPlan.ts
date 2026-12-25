import { api } from './api';
import type { AmirPlan, ExecutionResult } from './types';

export type ApplyAmirPlanResult = {
  success: boolean;
  appliedCount: number;
  error: string | null;
  warnings: string[];
};

/**
 * Execute a previewed AMIR plan step-by-step in order (AMIR_SPEC §3.6).
 * Stops on the first failed command; `appliedCount` reflects prior success so
 * callers can refresh the model and show the partial outcome honestly.
 */
export async function applyAmirPlan(
  plan: AmirPlan,
  execute: (command: unknown) => Promise<ExecutionResult> = (command) => api.executeOmcom(command),
): Promise<ApplyAmirPlanResult> {
  if (!plan.can_apply) {
    return { success: false, appliedCount: 0, error: 'Plan cannot be applied', warnings: [] };
  }

  let appliedCount = 0;
  const warnings: string[] = [];

  for (const step of plan.steps) {
    for (const command of step.commands) {
      let result: ExecutionResult;
      try {
        result = await execute(command);
      } catch (e) {
        return {
          success: false,
          appliedCount,
          error: e instanceof Error ? e.message : String(e),
          warnings,
        };
      }
      if (!result.success) {
        return {
          success: false,
          appliedCount,
          error: result.message || 'Command failed',
          warnings,
        };
      }
      appliedCount += 1;
      if (result.warnings?.length) {
        warnings.push(...result.warnings);
      }
    }
  }

  return { success: true, appliedCount, error: null, warnings };
}
