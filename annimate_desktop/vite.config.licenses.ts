import { defineConfig, mergeConfig } from 'vite';
import viteConfig from './vite.config.ts';

export default mergeConfig(
  viteConfig,
  defineConfig({
    build: {
      license: { fileName: '.vite/license.json' },
    },
  }),
);
