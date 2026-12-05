// The browser tests against a Chromium already on the machine (CHROMIUM_PATH), for hosts where
// the browser Playwright pins is not installed.
import base from './playwright.config.js';

export default { ...base, use: { ...base.use, launchOptions: { executablePath: process.env.CHROMIUM_PATH ?? '/opt/pw-browsers/chromium' } } };
