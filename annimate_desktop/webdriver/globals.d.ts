declare namespace WebdriverIO {
  interface Capabilities {
    'tauri:options'?: {
      application?: string;
    };
  }
}

interface Window {
  __WEBDRIVER_CONSOLE_ISSUES__: string[];
}
