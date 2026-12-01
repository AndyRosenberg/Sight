import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite";

// The frontend never learns which host it runs on. In the desktop app the
// bridge is Tauri IPC; in the browser it is `sight serve`. Both answer the
// same four questions, so there is one frontend and no "web mode".
const API = process.env.SIGHT_API ?? "http://127.0.0.1:7878";

export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: { ignored: ["**/src-tauri/**", "**/target/**"] },
    proxy: {
      "/api": { target: API, changeOrigin: true },
    },
  },
});
