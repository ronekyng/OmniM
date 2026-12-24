import { defineConfig, devices } from '@playwright/test';

/** PERFORMANCE §5 (UI-PRF-05): 8-hour memory soak on dedicated ports
 *  (API 3110, web 5184; persistent data/log directories under /root/.cache) so it never collides with the default e2e suite.
 *  Run: `SOAK=1 npm run test:soak` (default 8 h, 60 s samples; SOAK_MS /
 *  SOAK_INTERVAL_MS override for smoke runs). */
export default defineConfig({
  testDir: './e2e',
  testMatch: '**/soak.spec.ts',
  globalSetup: './e2e/soak-setup.ts',
  timeout: 0,
  expect: { timeout: 15_000 },
  fullyParallel: false,
  workers: 1,
  reporter: [['line']],
  use: {
    baseURL: 'http://127.0.0.1:5184',
    trace: 'off',
    video: 'off',
  },
  projects: [{ name: 'chromium', use: { ...devices['Desktop Chrome'] } }],
  webServer: [
    {
      command: 'cargo run --quiet --bin omnim',
      cwd: '..',
      url: 'http://127.0.0.1:3110/api/health',
      reuseExistingServer: false,
      timeout: 240_000,
      env: {
        OMNIM_PORT: '3110',
        OMNIM_EPHEMERAL: '1',
        OMNIM_PROJECTS_DIR: '/root/.cache/omnim-soak',
      },
    },
    {
      command: 'npm run dev -- --host 127.0.0.1 --port 5184 --bypass-lock',
      url: 'http://127.0.0.1:5184',
      reuseExistingServer: false,
      timeout: 90_000,
      env: {
        OMNIM_API_URL: 'http://127.0.0.1:3110',
      },
    },
  ],
});
