import { defineConfig, devices } from '@playwright/test';

/** CMP-01 (COMPATIBILITY §2): full candidate browser matrix (Chromium, Firefox,
 *  WebKit). Run with `npm run test:matrix`. Kept separate from the default
 *  Chromium suite so the full matrix runs per candidate release. */
export default defineConfig({
  testDir: './e2e',
  testMatch: '**/compatMatrix.spec.ts',
  globalSetup: './e2e/global-setup.ts',
  timeout: 60_000,
  expect: { timeout: 10_000 },
  fullyParallel: false,
  workers: 1,
  reporter: [['list']],
  use: {
    baseURL: 'http://127.0.0.1:5174',
    trace: 'retain-on-failure',
  },
  projects: [
    { name: 'chromium', use: { ...devices['Desktop Chrome'] } },
    { name: 'firefox', use: { ...devices['Desktop Firefox'] } },
    { name: 'webkit', use: { ...devices['Desktop Safari'] } },
  ],
  webServer: [
    {
      command: 'cargo run --quiet --bin omnim',
      cwd: '..',
      url: 'http://127.0.0.1:3100/api/health',
      reuseExistingServer: false,
      timeout: 240_000,
      env: {
        OMNIM_PORT: '3100',
        OMNIM_EPHEMERAL: '1',
        OMNIM_PROJECTS_DIR: '/tmp/opencode/omnim-e2e',
      },
    },
    {
      command: 'npm run dev -- --host 127.0.0.1 --port 5174 --bypass-lock',
      url: 'http://127.0.0.1:5174',
      reuseExistingServer: false,
      timeout: 90_000,
      env: {
        OMNIM_API_URL: 'http://127.0.0.1:3100',
      },
    },
  ],
});
