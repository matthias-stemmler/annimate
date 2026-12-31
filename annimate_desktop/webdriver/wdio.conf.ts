import { spawnSync } from 'node:child_process';
import { createRequire } from 'node:module';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = fileURLToPath(new URL('.', import.meta.url));

export const config: WebdriverIO.Config = {
  specs: ['./tests/**/*.ts'],
  // The spec files share one app instance, so they can't run in parallel
  maxInstances: 1,
  capabilities: [
    {
      'tauri:options': {
        // `@wdio/tauri-service` needs the absolute path
        // including the file extension
        application: path.resolve(
          __dirname,
          '../../target/debug',
          process.platform === 'win32' ? 'Annimate.exe' : 'Annimate',
        ),
      },
    },
  ],
  services: [
    [
      '@wdio/tauri-service',
      {
        captureBackendLogs: true,
        captureFrontendLogs: true,
      },
    ],
  ],
  reporters: ['spec'],
  framework: 'mocha',
  mochaOpts: {
    require: ['./hooks.ts'],
    timeout: 60000,
    ui: 'bdd',
  },

  // Runs before the `onPrepare` hook of `@wdio/tauri-service`,
  // which starts the app, so the app can be built here
  onPrepare: () => {
    const desktopDir = path.resolve(__dirname, '..');

    // Pretend old version to test the update mechanism
    // Note that the version shown in the About dialog is still taken from `Cargo.toml` via annimate_core
    const configFile = path.resolve(
      desktopDir,
      'src-tauri',
      'tauri.conf.webdriver.json',
    );

    const tauriCli = createRequire(
      path.resolve(desktopDir, 'package.json'),
    ).resolve('@tauri-apps/cli/tauri.js');

    const result = spawnSync(
      process.execPath,
      [tauriCli, 'build', '--debug', '--no-bundle', '--config', configFile],
      {
        cwd: desktopDir,
        env: {
          ...process.env,
          NODE_ENV: 'production',
          // WebdriverIO adds its tsx loader to NODE_OPTIONS, which would then
          // also apply to the Vite build and break `import.meta.resolve` in
          // `@vitejs/plugin-react`'s React Compiler preset
          NODE_OPTIONS: undefined,
        },
        stdio: 'inherit',
      },
    );
    if (result.status !== 0) {
      throw new Error(`tauri build failed with exit code ${result.status}`);
    }
  },
};
