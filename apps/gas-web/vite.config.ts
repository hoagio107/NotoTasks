import fs from 'node:fs';
import path from 'node:path';
import { defineConfig, type Plugin } from 'vite';
import react from '@vitejs/plugin-react';
import tailwindcss from '@tailwindcss/vite';

/**
 * Bundles the built JS + CSS into a single self-contained `dist/gas/index.html`
 * and copies `gas/Code.gs` + `gas/appsscript.json` alongside it so `dist/gas/`
 * can be deployed directly to Google Apps Script via `clasp push` or copy-paste.
 */
function gasSingleFileBundlePlugin(): Plugin {
  return {
    name: 'gas-singlefile-bundle',
    apply: 'build',
    closeBundle() {
      const distDir = path.resolve(__dirname, 'dist');
      const gasOutDir = path.resolve(distDir, 'gas');
      const gasSrcDir = path.resolve(__dirname, 'gas');
      const assetsDir = path.resolve(distDir, 'assets');
      const htmlPath = path.resolve(distDir, 'index.html');

      if (!fs.existsSync(htmlPath)) return;

      const cssParts: string[] = [];
      const jsParts: string[] = [];

      if (fs.existsSync(assetsDir)) {
        for (const file of fs.readdirSync(assetsDir).sort()) {
          const full = path.join(assetsDir, file);
          if (file.endsWith('.css')) {
            cssParts.push(fs.readFileSync(full, 'utf8'));
          } else if (file.endsWith('.js')) {
            jsParts.push(fs.readFileSync(full, 'utf8'));
          }
        }
      }

      const safeCss = cssParts.join('\n').replace(/<\/style>/gi, '<\\/style>');
      const safeJs = jsParts.join('\n').replace(/<\/script>/gi, '<\\/script>');

      let html = fs.readFileSync(htmlPath, 'utf8');
      html = html.replace(/<link[^>]+rel=["']stylesheet["'][^>]*>/gi, '');
      html = html.replace(/<script[^>]+src=["'][^"']+["'][^>]*><\/script>/gi, '');
      html = html.replace('</head>', () => `<style>\n${safeCss}\n</style>\n</head>`);
      html = html.replace('</body>', () => `<script>\n${safeJs}\n</script>\n</body>`);

      fs.mkdirSync(gasOutDir, { recursive: true });
      fs.writeFileSync(path.join(gasOutDir, 'index.html'), html, 'utf8');

      if (fs.existsSync(gasSrcDir)) {
        for (const file of fs.readdirSync(gasSrcDir)) {
          fs.copyFileSync(path.join(gasSrcDir, file), path.join(gasOutDir, file));
        }
      }
    },
  };
}

export default defineConfig({
  plugins: [react(), tailwindcss(), gasSingleFileBundlePlugin()],
  resolve: {
    alias: {
      '@': path.resolve(__dirname, './src'),
    },
  },
  build: {
    outDir: 'dist',
    emptyOutDir: true,
    cssCodeSplit: false,
    assetsInlineLimit: 100000000,
    rollupOptions: {
      output: {
        format: 'iife',
        inlineDynamicImports: true,
        entryFileNames: 'assets/bundle.js',
        assetFileNames: 'assets/[name][extname]',
      },
    },
  },
});
