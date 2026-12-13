import { expect, test } from '@playwright/test';

/** I18N_L10N §6 (UI-I18N-05): the pseudo-locale brackets and accents every
 *  i18n message so truncation and hardcoded strings surface. It is a
 *  diagnostics mode reached through storage, never the language switcher. */

test.use({ locale: 'en-US' });

test('pseudo-locale renders bracketed, accented copy and lang=en-XA', async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem('omnim.locale', 'pseudo'));
  await page.goto('/projects');
  expect(await page.evaluate(() => document.documentElement.lang)).toBe('en-XA');

  await page.getByRole('button', { name: /Open sample project/ }).click();
  await expect(page.locator('.title-bar')).toBeVisible({ timeout: 20_000 });

  // t()-driven copy in the settings dialog is bracketed and accented. The
  // command registry titles are still English (tracked as an I18N-05 finding),
  // so the dialog opens through the palette here.
  await page.keyboard.press('ControlOrMeta+K');
  await page.getByRole('combobox').fill('Settings and about');
  await page.keyboard.press('Enter');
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
});
