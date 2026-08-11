import { defineConfig } from "vite";

export default defineConfig({
  // Tauri expects a fixed port in dev.
  clearScreen: false,
  server: { port: 1420, strictPort: true },
  envPrefix: ["VITE_", "TAURI_"],
  build: { target: "es2022", minify: "esbuild" },
});
