export const mochaHooks = {
  // Fails a test if the frontend logged anything or had an uncaught error,
  // which `src/webdriver.ts` collects
  afterEach: async () => {
    const issues = await browser.execute(
      () => window.__WEBDRIVER_CONSOLE_ISSUES__,
    );

    if (issues.length > 0) {
      throw new Error(`Unexpected frontend output:\n${issues.join('\n')}`);
    }
  },

  // `@wdio/tauri-service` uses one app instance for all spec files,
  // but starts a new one if the app is gone,
  // so quit the app to give each of them a fresh one
  afterAll: async () => {
    // WebdriverIO throws when the last window is closed
    await browser.closeWindow().catch(() => undefined);
  },
};
