// Only part of the frontend in WebDriver mode, see `vite.config.webdriver.ts`

import '@wdio/tauri-plugin';

declare global {
  interface Window {
    __WEBDRIVER_CONSOLE_ISSUES__: string[];
  }
}

// Collected here so the WebDriver tests can fail on them,
// see `webdriver/hooks.ts`
window.__WEBDRIVER_CONSOLE_ISSUES__ = [];

const formatConsoleArg = (arg: unknown): string => {
  if (arg instanceof Error) {
    // WebKit's stack doesn't start with the name and message
    const header = String(arg);
    return arg.stack?.startsWith(header)
      ? arg.stack
      : `${header}\n${arg.stack}`;
  }

  if (typeof arg === 'string') {
    return arg;
  }

  // `JSON.stringify` throws for circular structures
  // and returns `undefined` for functions and `undefined`
  let json: string | undefined;
  try {
    json = JSON.stringify(arg) as string | undefined;
  } catch {
    // Fall through
  }

  return json ?? String(arg);
};

const recordConsoleIssue = (kind: string, ...args: unknown[]) => {
  window.__WEBDRIVER_CONSOLE_ISSUES__.push(
    [kind, ...args.map(formatConsoleArg)].join(' '),
  );
};

const IGNORED_CONSOLE_PREFIXES = [
  // On Windows, the WebDriver server sends script results
  // through the channel of Tauri's IPC,
  // which logs that it can't read them
  'JSON error: invalid type: null, expected u32',
  // The WebdriverIO Tauri plugin logs its own status
  '[WDIO',
];

for (const method of ['debug', 'error', 'info', 'log', 'warn'] as const) {
  const original = console[method];
  console[method] = (...args: unknown[]) => {
    const [first] = args;
    const ignored =
      typeof first === 'string' &&
      IGNORED_CONSOLE_PREFIXES.some((prefix) => first.startsWith(prefix));

    if (!ignored) {
      recordConsoleIssue(`console.${method}:`, ...args);
    }
    original(...args);
  };
}

window.addEventListener('error', (event) => {
  recordConsoleIssue('Uncaught error:', event.error ?? event.message);
});

window.addEventListener('unhandledrejection', (event) => {
  recordConsoleIssue('Unhandled rejection:', event.reason);
});
