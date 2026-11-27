// The Reports journey of Demo 1 (D-8707) against a stack of its own: scripts/demo-scale.mjs loads
// the corpus into var/e2e-reports at a small scale with more orders than the scan bound (10,000),
// declares the report before any record, recounts it, and starts the stack on ports 4230/4231.
//
//   npm run e2e:reports
import { fileURLToPath } from 'node:url';
import { defineConfig, devices } from '@playwright/test';

const root = fileURLToPath(new URL('../..', import.meta.url)).replace(/[\/]$/, '');

export default defineConfig({
  testDir: '.',
  testMatch: 'reports.spec.js',
  outputDir: './test-results',
  fullyParallel: false,
  workers: 1,
  retries: 0,
  timeout: 120_000,
  expect: { timeout: 30_000 },
  reporter: [['list']],
  // The installed Chrome, so the journey needs no browser download.
  use: { baseURL: 'http://127.0.0.1:4230', trace: 'retain-on-failure', ...devices['Desktop Chrome'], channel: 'chrome', viewport: { width: 1280, height: 860 } },
  webServer: [
    {
      command: 'node scripts/demo-scale.mjs --scale tiny --count commerce__order=10200 --db var/e2e-reports/strata.db --bff-port 4230 --backend-port 4231 --quiet',
      cwd: root,
      url: 'http://127.0.0.1:4230/api/session',
      reuseExistingServer: false,
      // The first run builds the loader and the stack and loads about 10,500 records.
      timeout: 1_800_000,
    },
  ],
});
