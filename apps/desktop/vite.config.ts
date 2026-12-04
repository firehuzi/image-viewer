import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// Tauri serves the dev build on a fixed port and injects TAURI_DEV_HOST when
// running on a device/over the network. This mirrors the standard Tauri v2
// + Vite setup.
const host = process.env.TAURI_DEV_HOST;

export default defineConfig({
  plugins: [react()],
  // Keep Tauri's CLI output readable.
  clearScreen: false,
  server: {
    port: 5173,
    strictPort: true,
    host: host || false,
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 5174,
        }
      : undefined,
    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
  build: {
    target: "chrome105",
    minify: "esbuild",
    sourcemap: false,
  },
});
