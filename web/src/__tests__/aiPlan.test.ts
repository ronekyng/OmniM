import { describe, expect, it, vi } from 'vitest';
import { applyAmirPlan } from '../shared/aiPlan';
import type { AmirPlan, ExecutionResult } from '../shared/types';

function makePlan(overrides: Partial<AmirPlan> = {}): AmirPlan {
  return {
    steps: [
      {
        index: 1,
        agent: 'general',
        summary: 'Step 1',
        explanation: null,
        confidence: 0.9,
        risk: 'low',
        commands: [{ id: 'cmd-1' }, { id: 'cmd-2' }],
        issues: [],
      },
    ],
    confidence: 0.9,
    risk: 'low',
    can_apply: true,
    requires_confirmation: true,
    warnings: [],
    repairs: [],
    sources: [],
    ...overrides,
  };
}

function result(overrides: Partial<ExecutionResult> = {}): ExecutionResult {
  return { success: true, message: 'ok', created_ids: [], warnings: [], ...overrides };
}

describe('applyAmirPlan', () => {
  it('executes commands in order and aggregates warnings', async () => {
    const execute = vi.fn(async (_command: unknown): Promise<ExecutionResult> => result());
    execute
      .mockResolvedValueOnce(result({ warnings: ['approx'] }))
      .mockResolvedValueOnce(result());
    const outcome = await applyAmirPlan(makePlan(), execute);

    expect(execute).toHaveBeenCalledTimes(2);
    expect(execute.mock.calls[0][0]).toEqual({ id: 'cmd-1' });
    expect(execute.mock.calls[1][0]).toEqual({ id: 'cmd-2' });
    expect(outcome).toEqual({
      success: true,
      appliedCount: 2,
      error: null,
      warnings: ['approx'],
    });
  });

  it('stops at the first failed command and reports partial progress', async () => {
    const execute = vi.fn(async (_command: unknown): Promise<ExecutionResult> => result());
    execute
      .mockResolvedValueOnce(result())
      .mockResolvedValueOnce(result({ success: false, message: 'validation failed: bad target' }))
      .mockResolvedValueOnce(result());
    const outcome = await applyAmirPlan(makePlan(), execute);

    expect(execute).toHaveBeenCalledTimes(2);
    expect(outcome.success).toBe(false);
    expect(outcome.appliedCount).toBe(1);
    expect(outcome.error).toContain('bad target');
  });

  it('never calls the executor when the plan cannot be applied', async () => {
    const execute = vi.fn(async (_command: unknown): Promise<ExecutionResult> => result());
    const outcome = await applyAmirPlan(makePlan({ can_apply: false }), execute);

    expect(execute).not.toHaveBeenCalled();
    expect(outcome.success).toBe(false);
    expect(outcome.appliedCount).toBe(0);
  });

  it('turns a thrown transport error into a failed outcome', async () => {
    const execute = vi.fn(async (_command: unknown): Promise<ExecutionResult> => result());
    execute.mockRejectedValueOnce(new Error('network down'));
    const outcome = await applyAmirPlan(makePlan(), execute);

    expect(outcome.success).toBe(false);
    expect(outcome.appliedCount).toBe(0);
    expect(outcome.error).toBe('network down');
  });
});
