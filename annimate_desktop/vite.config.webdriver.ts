import { defineConfig, mergeConfig } from 'vite';
import viteConfig from './vite.config.ts';

console.log('--- Building in WebDriver mode ---');

// Adds what the WebDriver tests need in the frontend, see `src/webdriver.ts`
export default mergeConfig(
  viteConfig,
  defineConfig({
    plugins: [
      {
        name: 'annimate:webdriver',
        transformIndexHtml: {
          order: 'pre',
          handler: () => [
            {
              tag: 'script',
              attrs: { type: 'module', src: '/src/webdriver.ts' },
              injectTo: 'head',
            },
          ],
        },
      },
    ],
  }),
);
