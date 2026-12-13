import { expect, test } from '@playwright/test';

/** I18N_L10N §6 (UI-I18N-05): the pseudo-locale brackets and accents every
 *  i18n message so truncation and hardcoded strings surface. It is a
 *  diagnostics mode reached through storage, never the language switcher. */

test.use({ locale: 'en-US' });

test('pseudo-locale renders bracketed, accented copy and lang=en-XA', async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem('omnim.locale', 'pseudo'));
  await page.goto('/projects');
  expect(await page.evaluate(() => document.documentElement.lang)).toBe('en-XA');

  await page.locator('.sample-button').click();
  await expect(page.locator('.title-bar')).toBeVisible({ timeout: 20_000 });

  // t()-driven copy in the settings dialog is bracketed and accented. The
  // command registry titles are still English (tracked as an I18N-05 finding),
  // so the dialog opens through the palette here.
  await page.getByTestId('open-settings').click();
  const dialog = page.locator('.settings-dialog');
  await expect(dialog).toBeVisible();
  const text = (await dialog.textContent()) ?? '';
  expect(text).toContain('⟦');
  // The English source must not leak through unchanged.
  expect(text).not.toContain('Settings');
  expect(text).not.toContain('General');

  // Longer pseudo strings must not overflow the dialog horizontally.
  const overflow = await dialog.evaluate((el) => el.scrollWidth - el.clientWidth);
  expect(overflow).toBeLessThanOrEqual(1);

  await test.info().attach('pseudo-locale.png', {
    body: await page.screenshot(),
    contentType: 'image/png',
  });

  // Shell chrome no longer leaks raw English: title bar, toolbar, status bar
  // and the properties panel all render pseudoized copy.
  for (const selector of ['.title-bar', '.main-toolbar', '.status-bar', 'aside']) {
    const surface = page.locator(selector).first();
    if (!(await surface.count())) continue;
    const text = (await surface.textContent()) ?? '';
    // Any Latin word stack would mean a hardcoded string slipped through.
    expect(text, selector).not.toMatch(/\b(Save|Create|Delete|Object|Properties|Settings|Viewport|Grid)\b/);
  }

  // The command palette and its entries are keyed now, so they pseudoize too.
  await page.keyboard.press('Escape');
  await page.keyboard.press('ControlOrMeta+K');
  const palette = page.getByRole('dialog', { name: /^⟦/ });
  await expect(palette).toBeVisible();
  const paletteText = (await palette.textContent()) ?? '';
  expect(paletteText).toContain('⟦');
  expect(paletteText).not.toContain('Save project');
});
