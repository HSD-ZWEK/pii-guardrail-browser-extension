import { access, readFile } from 'node:fs/promises';
import path from 'node:path';
import { expect, test } from '@playwright/test';
import { ExtensionHarness } from './harness';

// Each site is served from its DOM fixture under the real host name, so the
// manifest match patterns and the adapter selection run exactly as in the
// wild, without an account and without any request leaving the machine.
const SITES = [
  { host: 'chatgpt.com', url: 'https://chatgpt.com/', fixture: 'chatgpt-classic.html' },
  { host: 'chat.kiconnect.nrw', url: 'https://chat.kiconnect.nrw/app', fixture: 'kiconnect.html' },
  { host: 'copilot.cloud.microsoft', url: 'https://copilot.cloud.microsoft/chat', fixture: 'copilot.html' },
];

const SAMPLE = 'Matrikelnummer 1012345, Erika Mustermann, erika@example.org';

for (const site of SITES) {
  test(`extension is injected and reviews a paste on ${site.host}`, async () => {
    const buildDir = path.resolve('dist');
    await access(path.join(buildDir, 'manifest.json'));
    const fixture = await readFile(path.resolve('tests/fixtures/site-dom', site.fixture), 'utf8');
    const harness = await ExtensionHarness.launch({
      buildDir,
      headless: true,
      viewport: { width: 1200, height: 800 },
      locale: 'de-DE',
      timezoneId: 'Europe/Berlin',
      deepDiagnostics: false,
      recordTrace: false,
    });
    try {
      await harness.configure({ nerProvider: 'off', enabled: true });
      await harness.context.route('**/*', (route) => {
        const url = new URL(route.request().url());
        if (url.hostname === site.host && route.request().resourceType() === 'document') {
          return route.fulfill({
            status: 200,
            contentType: 'text/html; charset=utf-8',
            body: `<!doctype html><html><head><meta charset="utf-8"></head><body>${fixture}</body></html>`,
          });
        }
        return route.abort();
      });

      const page = harness.page;
      await page.goto(site.url);

      const patched = await page.evaluate(
        () => !/\[native code\]/.test(String(navigator.clipboard.writeText)),
      );
      expect(patched, 'clipboard interceptor (main world) was not injected').toBe(true);

      const composer = page.locator('form textarea, [contenteditable="true"]').first();
      await composer.focus();
      await page.evaluate(async (text) => {
        const data = new DataTransfer();
        data.setData('text/plain', text);
        document.activeElement?.dispatchEvent(
          new ClipboardEvent('paste', { clipboardData: data, bubbles: true, cancelable: true }),
        );
      }, SAMPLE);

      await expect(page.locator('#pg-review-overlay-host')).toHaveCount(1, { timeout: 15_000 });
    } finally {
      await harness.close();
    }
  });
}
