import { expect, test, type Page } from '@playwright/test';

test.use({ locale: 'en-US' });

async function hasObject(page: Page, name: string): Promise<boolean> {
  return page.evaluate(async (target) => {
    const objects = await fetch('/api/objects').then((r) => r.json());
    return Array.isArray(objects) && objects.some((obj: { name?: string }) => obj.name === target);
  }, name);
}

/** P9-S1..S3: AI plans preview first, validate against the model, and only
 *  mutate after explicit confirmation; invalid plans cannot be applied. */
test('AI plan preview requires confirmation and blocks invalid commands', async ({ page }) => {
  test.setTimeout(120_000);
  await page.goto('/projects');
  await page.locator('.sample-button').click();
  await expect(page.locator('.title-bar')).toBeVisible({ timeout: 20_000 });

  const dock = page.locator('.bottom-panel');
  await dock.locator('.omni-toggles button', { hasText: '>_ Console' }).click();
  const panel = dock.locator('.omni-panel');
  await panel.locator('.omni-tab', { hasText: 'AI' }).click();

  const input = panel.locator('textarea.aichat-input');
  await expect(input).toBeVisible();

  // Multi-step plan: preview only, nothing applied yet.
  expect(await hasObject(page, 'PlanWall')).toBe(false);
  expect(await hasObject(page, 'PlanColumn')).toBe(false);
  await input.fill('create wall and column');
  await panel.locator('button.aichat-send').click();

  const plan = panel.locator('.ai-plan').last();
  await expect(plan).toBeVisible();
  await expect(plan.locator('.ai-plan-step')).toHaveCount(2);
  await expect(plan.locator('.ai-plan-step-summary').first()).toContainText('PlanWall');
  await expect(plan.locator('.ai-plan-warning')).toContainText(/multiple steps/i);
  await expect(plan.locator('.ai-plan-confidence')).toContainText('88%');
  const apply = plan.getByRole('button', { name: 'Apply plan' });
  await expect(apply).toBeEnabled();
  expect(await hasObject(page, 'PlanWall')).toBe(false);
  expect(await hasObject(page, 'PlanColumn')).toBe(false);

  // Explicit confirmation executes every step.
  await apply.click();
  await expect(plan.getByRole('status')).toContainText('Plan applied', { timeout: 10_000 });
  await expect.poll(() => hasObject(page, 'PlanWall'), { timeout: 10_000 }).toBe(true);
  await expect.poll(() => hasObject(page, 'PlanColumn'), { timeout: 10_000 }).toBe(true);

  // Preview-time validation: missing target -> visible issue, Apply disabled.
  await input.fill('delete missing wall');
  await panel.locator('button.aichat-send').click();
  const badPlan = panel.locator('.ai-plan').last();
  await expect(badPlan).toBeVisible();
  await expect(badPlan.locator('.ai-plan-issue')).toHaveCount(1);
  await expect(badPlan.locator('.ai-plan-issue')).toContainText(/Target not found/i);
  await expect(badPlan.locator('.ai-plan-warning')).toContainText(/high-risk/i);
  await expect(badPlan.getByRole('button', { name: 'Apply plan' })).toBeDisabled();

  // Low confidence warning + discard keeps the model untouched.
  await input.fill('maybe create a wall');
  await panel.locator('button.aichat-send').click();
  const lowPlan = panel.locator('.ai-plan').last();
  await expect(lowPlan.locator('.ai-plan-warning')).toContainText(/below 80%/i);
  await lowPlan.getByRole('button', { name: 'Discard' }).click();
  await expect(lowPlan).toContainText('Plan discarded');
  expect(await hasObject(page, 'UnsureWall')).toBe(false);
});

// P9-S4: local guidance retrieval shows citations without mutating the model.
test('RAG standards retrieval shows local citations without applying', async ({ page }) => {
  test.setTimeout(120_000);
  await page.goto('/projects');
  await page.locator('.sample-button').click();
  await expect(page.locator('.title-bar')).toBeVisible({ timeout: 20_000 });

  const dock = page.locator('.bottom-panel');
  await dock.locator('.omni-toggles button', { hasText: '>_ Console' }).click();
  const panel = dock.locator('.omni-panel');
  await panel.locator('.omni-tab', { hasText: 'AI' }).click();
  const input = panel.locator('textarea.aichat-input');

  await input.fill('fire rated wall guidance');
  await panel.locator('button.aichat-send').click();
  const plan = panel.locator('.ai-plan').last();
  await expect(plan).toBeVisible();
  await expect(plan).toContainText('RatedWall');

  const sources = plan.locator('.ai-plan-sources');
  await expect(sources).toBeVisible();
  await expect(sources.locator('.ai-plan-source-id').first()).toHaveText('STD-WALL-01');
  await sources.locator('summary').click();
  await expect(sources).toContainText('Local guidance citations');
  await expect(sources).toContainText('fixtures/standards/');
  await expect(sources).toContainText('200 mm');
  expect(await hasObject(page, 'RatedWall')).toBe(false);
});

// P9-S5: the current selection is sent so `selected` references auto-repair.
test('AI preview shows auto-corrected selected reference', async ({ page }) => {
  test.setTimeout(120_000);
  await page.goto('/projects');
  await page.locator('.sample-button').click();
  await expect(page.locator('.title-bar')).toBeVisible({ timeout: 20_000 });
  await page.locator('.tree-node').first().click();

  const dock = page.locator('.bottom-panel');
  await dock.locator('.omni-toggles button', { hasText: '>_ Console' }).click();
  const panel = dock.locator('.omni-panel');
  await panel.locator('.omni-tab', { hasText: 'AI' }).click();
  const input = panel.locator('textarea.aichat-input');

  await input.fill('delete selected object');
  await panel.locator('button.aichat-send').click();
  const plan = panel.locator('.ai-plan').last();
  await expect(plan).toBeVisible();
  const repairs = plan.locator('.ai-plan-repairs');
  await expect(repairs).toBeVisible();
  await expect(repairs).toContainText('References auto-corrected (1)');
  await expect(plan.locator('.ai-plan-repair')).toContainText('resolved to the current selection');
  await expect(plan.locator('.ai-plan-repair')).toContainText('selected');
  await expect(plan.getByRole('button', { name: 'Apply plan' })).toBeEnabled();
  await plan.getByRole('button', { name: 'Discard' }).click();
  await expect(plan).toContainText('Plan discarded');
});

// P9-S6: cross-domain requests fan out to domain agents and merge steps.
test('cross-domain AI request uses domain agents', async ({ page }) => {
  test.setTimeout(120_000);
  await page.goto('/projects');
  await page.locator('.sample-button').click();
  await expect(page.locator('.title-bar')).toBeVisible({ timeout: 20_000 });

  const dock = page.locator('.bottom-panel');
  await dock.locator('.omni-toggles button', { hasText: '>_ Console' }).click();
  const panel = dock.locator('.omni-panel');
  await panel.locator('.omni-tab', { hasText: 'AI' }).click();
  const input = panel.locator('textarea.aichat-input');

  await input.fill('create wall and pipe');
  await panel.locator('button.aichat-send').click();
  const plan = panel.locator('.ai-plan').last();
  await expect(plan).toBeVisible();
  await expect(plan.locator('.ai-plan-step')).toHaveCount(2);
  await expect(plan.locator('.ai-plan-step').nth(0)).toContainText('AgentWall');
  await expect(plan.locator('.ai-plan-step').nth(0)).toContainText('Agent: Building');
  await expect(plan.locator('.ai-plan-step').nth(1)).toContainText('AgentPipe');
  await expect(plan.locator('.ai-plan-step').nth(1)).toContainText('Agent: Plant');
  await expect(plan.getByRole('button', { name: 'Apply plan' })).toBeEnabled();
  await plan.getByRole('button', { name: 'Discard' }).click();
  await expect(plan).toContainText('Plan discarded');
});
