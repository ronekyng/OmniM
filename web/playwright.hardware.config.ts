import { defineConfig } from '@playwright/test';

/** PERFORMANCE §4.1 (UI-PRF-03): optional hardware-GPU perf run. Requires
 *  dev servers on 3100/5174 and WIN_CDP pointing at a hardware-GPU browser
 *  (e.g. Windows Chrome headless with --remote-debugging-port=9222). */
export default defineConfig({
  testDir: './e2e',
  testMatch: '**/perfHardware.spec.ts',
  timeout: 600_000,
  workers: 1,
  reporter: [['line']],
  use: { baseURL: 'http://127.0.0.1:5174' },
});
