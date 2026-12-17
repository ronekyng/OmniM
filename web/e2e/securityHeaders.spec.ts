import { expect, test } from '@playwright/test';

/** SECURITY_PRIVACY §5 (UI-SEC-04): production responses carry the contract
 *  CSP and hardening headers; the client hardening scan runs in
 *  `scripts/check_ui_contracts.py --hardening` (dangerous HTML escaping,
 *  javascript: URLs, post-install scripts). */

test('security headers ship with server responses', async ({ request }) => {
  // The Rust server (not the Vite dev server) owns production headers.
  const res = await request.get('http://127.0.0.1:3100/api/health');
  expect(res.status()).toBe(200);
  const headers = res.headers();

  expect(headers['content-security-policy']).toContain("default-src 'self'");
  expect(headers['content-security-policy']).toContain("script-src 'self'");
  expect(headers['content-security-policy']).not.toContain("'unsafe-eval'");
  expect(headers['x-content-type-options']).toBe('nosniff');
  expect(headers['referrer-policy']).toBe('no-referrer');
});
