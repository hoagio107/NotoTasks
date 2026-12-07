import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";
import fs from "fs";
import path from "path";

const desktopReactDir = fs.existsSync(path.resolve(__dirname, "./node_modules/react"))
  ? path.resolve(__dirname, "./node_modules/react")
  : path.resolve(__dirname, "../../node_modules/react");
const desktopReactDomDir = fs.existsSync(path.resolve(__dirname, "./node_modules/react-dom"))
  ? path.resolve(__dirname, "./node_modules/react-dom")
  : path.resolve(__dirname, "../../node_modules/react-dom");

// @ts-expect-error process is a nodejs global
const host = process.env.TAURI_DEV_HOST;

export default defineConfig(async () => ({
  plugins: [react(), tailwindcss()],
  build: {
    chunkSizeWarningLimit: 1200,
    rollupOptions: {
      input: {
        main: path.resolve(__dirname, "index.html"),
        widget: path.resolve(__dirname, "widget.html"),
      },
      output: {
        manualChunks(id) {
          const normalized = id.replace(/\\/g, "/");
          if (normalized.includes("/vendor/tldraw/")) return "vendor-tldraw";
          if (normalized.includes("/node_modules/d3/") || normalized.includes("/node_modules/d3-")) {
            return "vendor-d3";
          }
          if (normalized.includes("/vendor/mermaid/")) return "vendor-mermaid";
          if (normalized.includes("/vendor/mathlive/") || normalized.includes("/katex/")) return "vendor-math";
          if (normalized.includes("/vendor/recharts/") || normalized.includes("/node_modules/recharts/")) {
            return "vendor-recharts";
          }
          if (normalized.includes("/node_modules/shiki/") || normalized.includes("/node_modules/@shikijs/")) {
            return "vendor-shiki";
          }
          if (
            normalized.includes("/vendor/blocknote/") ||
            normalized.includes("/packages/editor/") ||
            normalized.includes("/node_modules/prosemirror-") ||
            normalized.includes("/node_modules/@tiptap/")
          ) {
            return "vendor-editor";
          }
          if (normalized.includes("/node_modules/react-force-graph-2d/") || normalized.includes("/node_modules/force-graph/")) {
            return "vendor-graph";
          }
          return undefined;
        },
      },
    },
  },
  optimizeDeps: {
    entries: ["index.html", "widget.html"],
    include: ["react-dom/server"],
    exclude: ["@blocknote/xl-ai", "@blocknote/xl-pdf-exporter"],
  },
  resolve: {
    alias: [
      { find: "@", replacement: path.resolve(__dirname, "./src") },
      { find: /^react$/, replacement: desktopReactDir },
      { find: /^react\/(.*)$/, replacement: `${desktopReactDir}/$1` },
      { find: /^react-dom$/, replacement: desktopReactDomDir },
      {
        find: /^react-dom\/server(\.js|\.node(\.js)?)?$/,
        replacement: path.resolve(desktopReactDomDir, "server.browser.js"),
      },
      { find: /^react-dom\/(.*)$/, replacement: `${desktopReactDomDir}/$1` },

      // Resolve @blocknote packages from source directly so we don't need to build them
      { find: "@blocknote/core", replacement: path.resolve(__dirname, "../../vendor/blocknote/packages/core/src") },
      { find: "@blocknote/react", replacement: path.resolve(__dirname, "../../vendor/blocknote/packages/react/src") },
      { find: "@blocknote/shadcn", replacement: path.resolve(__dirname, "../../vendor/blocknote/packages/shadcn/src") },
      { find: "@blocknote/code-block", replacement: path.resolve(__dirname, "../../vendor/blocknote/packages/code-block/src") },
      { find: "@blocknote/xl-multi-column", replacement: path.resolve(__dirname, "../../vendor/blocknote/packages/xl-multi-column/src") },
      { find: "@blocknote/xl-ai", replacement: path.resolve(__dirname, "../../vendor/blocknote/packages/xl-ai/src") },

      // Force all prosemirror-* to resolve from the SAME single copy
      { find: "prosemirror-state", replacement: path.resolve(__dirname, "../../node_modules/prosemirror-state") },
      { find: "prosemirror-view", replacement: path.resolve(__dirname, "../../node_modules/prosemirror-view") },
      { find: "prosemirror-model", replacement: path.resolve(__dirname, "../../node_modules/prosemirror-model") },
      { find: "prosemirror-transform", replacement: path.resolve(__dirname, "../../node_modules/prosemirror-transform") },
      { find: "prosemirror-commands", replacement: path.resolve(__dirname, "../../node_modules/prosemirror-commands") },
      { find: "prosemirror-history", replacement: path.resolve(__dirname, "../../node_modules/prosemirror-history") },
      { find: "prosemirror-keymap", replacement: path.resolve(__dirname, "../../node_modules/prosemirror-keymap") },
      { find: "prosemirror-schema-list", replacement: path.resolve(__dirname, "../../node_modules/prosemirror-schema-list") },
      { find: "prosemirror-dropcursor", replacement: path.resolve(__dirname, "../../node_modules/prosemirror-dropcursor") },
      { find: "prosemirror-gapcursor", replacement: path.resolve(__dirname, "../../node_modules/prosemirror-gapcursor") },
      { find: "prosemirror-inputrules", replacement: path.resolve(__dirname, "../../node_modules/prosemirror-inputrules") },
      { find: "prosemirror-tables", replacement: path.resolve(__dirname, "../../node_modules/prosemirror-tables") },

      // Vendor libraries - resolve from vendor/ directory
      { find: "mermaid", replacement: path.resolve(__dirname, "../../vendor/mermaid/dist/mermaid.core.mjs") },
      { find: "recharts", replacement: path.resolve(__dirname, "../../vendor/recharts/es6/index.js") },
      { find: /^tldraw\/tldraw\.css$/, replacement: path.resolve(__dirname, "../../vendor/tldraw/packages/tldraw/tldraw.css") },
      { find: "tldraw", replacement: path.resolve(__dirname, "../../vendor/tldraw/packages/tldraw/dist-esm/index.mjs") },

      // Stub out optional peer deps of @tiptap/extension-drag-handle
      { find: "@tiptap/extension-collaboration", replacement: path.resolve(__dirname, "./src/lib/stubs/tiptap-collaboration-stub.ts") },
      { find: "@tiptap/y-tiptap", replacement: path.resolve(__dirname, "./src/lib/stubs/tiptap-y-tiptap-stub.ts") },
      { find: "@tiptap/extension-node-range", replacement: path.resolve(__dirname, "./src/lib/stubs/tiptap-node-range-stub.ts") },
    ],
    dedupe: ["react", "react-dom", "prosemirror-highlight"],
  },
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: host ?? false,
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 1421,
        }
      : undefined,
    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
}));
