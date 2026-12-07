import fs from 'node:fs';
import path from 'node:path';
import { defineConfig, type Plugin } from 'vite';
import react from '@vitejs/plugin-react';
import tailwindcss from '@tailwindcss/vite';

/**
 * Emits a self-contained single-file `index.html` using Desktop's authentic TasksView UI
 * into `apps/gas-web/dist/gas/` alongside `Code.gs` and `appsscript.json`.
 *
 * The JS bundle is embedded as pure Base64 (`[A-Za-z0-9+/=]`) inside a `text/plain` script tag
 * and decoded at runtime so Google Apps Script's server-side `HtmlService` HTML parser can NEVER
 * corrupt HTML-like string literals (`<!--`, `<script`, `</body>`, `</html>`, `?>`) inside libraries
 * like DOMPurify or ReactDOM.
 */
function desktopGasSingleFilePlugin(): Plugin {
  return {
    name: 'desktop-gas-singlefile-bundle',
    apply: 'build',
    closeBundle() {
      const distDir = path.resolve(__dirname, 'dist-gas');
      const assetsDir = path.resolve(distDir, 'assets');
      const htmlPath = path.resolve(distDir, 'gas.html');
      const gasOutDir = path.resolve(__dirname, '../gas-web/dist/gas');
      const gasSrcDir = path.resolve(__dirname, '../gas-web/gas');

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
      const jsB64 = Buffer.from(jsParts.join('\n'), 'utf8').toString('base64');

      const bootstrapScript = [
        '(function(){',
        '  function showBootError(msg){',
        '    var root=document.getElementById("root");',
        '    if(!root)return;',
        '    root.textContent="";',
        '    root.style.display="block";',
        '    root.style.padding="24px";',
        '    root.style.color="#dc2626";',
        '    var h=document.createElement("h3");',
        '    h.textContent="NotoPlus Tasks Web Error";',
        '    var p=document.createElement("pre");',
        '    p.style.whiteSpace="pre-wrap";',
        '    p.style.fontSize="12px";',
        '    p.textContent=String(msg);',
        '    root.appendChild(h);',
        '    root.appendChild(p);',
        '  }',
        '  window.addEventListener("error",function(e){',
        '    showBootError((e&&e.message?e.message:"Script error")+"\\n"+(e&&e.error&&e.error.stack?e.error.stack:""));',
        '  });',
        '  window.addEventListener("unhandledrejection",function(e){',
        '    var r=e&&e.reason;',
        '    showBootError("Unhandled promise: "+(r&&r.stack?r.stack:r));',
        '  });',
        '  try{',
        '    var payloadEl=document.getElementById("__notoplus_js_b64__");',
        '    var b64=payloadEl?payloadEl.textContent.replace(/\\s+/g,""):"";',
        '    var bin=atob(b64);',
        '    var len=bin.length;',
        '    var bytes=new Uint8Array(len);',
        '    for(var i=0;i<len;i++){bytes[i]=bin.charCodeAt(i);}',
        '    var code=new TextDecoder("utf-8").decode(bytes);',
        '    var tag=document.createElement("script");',
        '    tag.textContent=code;',
        '    document.body.appendChild(tag);',
        '  }catch(err){',
        '    showBootError(err&&err.stack?err.stack:err);',
        '  }',
        '})();',
      ].join('\n');

      let html = fs.readFileSync(htmlPath, 'utf8');
      html = html.replace(/<link[^>]+rel=["']stylesheet["'][^>]*>/gi, '');
      html = html.replace(/<script[^>]+src=["'][^"']+["'][^>]*><\/script>/gi, '');
      html = html.replace('</head>', () => `<style>\n${safeCss}\n</style>\n</head>`);
      html = html.replace(
        '</body>',
        () =>
          `<script id="__notoplus_js_b64__" type="text/plain">${jsB64}</script>\n<script>\n${bootstrapScript}\n</script>\n</body>`,
      );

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
  plugins: [react(), tailwindcss(), desktopGasSingleFilePlugin()],
  resolve: {
    alias: [
      {
        find: /.*tablerIconLoader(\.ts)?$/,
        replacement: path.resolve(__dirname, './src/gas/gasTablerIconLoader.ts'),
      },
      {
        find: '@',
        replacement: path.resolve(__dirname, './src'),
      },
    ],
  },
  build: {
    outDir: 'dist-gas',
    emptyOutDir: true,
    cssCodeSplit: false,
    assetsInlineLimit: 100000000,
    rollupOptions: {
      input: path.resolve(__dirname, 'gas.html'),
      output: {
        format: 'iife',
        inlineDynamicImports: true,
        entryFileNames: 'assets/gas-bundle.js',
        assetFileNames: 'assets/[name][extname]',
      },
    },
  },
});
