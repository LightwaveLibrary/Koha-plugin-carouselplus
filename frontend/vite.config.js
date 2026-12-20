// Builds one entry at a time (ENTRY=carousel or ENTRY=configure), each into a single
// file with a fixed name, so the plugin's static routes (api/staticapi.json) can list them.
import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import { fileURLToPath } from 'node:url';

const entry = process.env.ENTRY || 'carousel';
const outDir = fileURLToPath(new URL('../plugin/Koha/Plugin/Pro/Koha/CarouselPlus/dist', import.meta.url));

export default defineConfig({
  plugins: [svelte()],
  test: { environment: 'node', include: ['src/**/*.test.js'] },
  build: {
    outDir,
    emptyOutDir: entry === 'carousel', // the first build clears, the second adds
    target: 'es2020',
    cssCodeSplit: false,
    rolldownOptions: {
      input: fileURLToPath(new URL(`src/${entry}/main.js`, import.meta.url)),
      output: {
        codeSplitting: false,
        format: 'es',
        entryFileNames: `${entry}.js`,
        assetFileNames: (info) => (info.names?.[0] || info.name || '').endsWith('.css') ? `${entry}.css` : '[name][extname]',
      },
    },
  },
});
