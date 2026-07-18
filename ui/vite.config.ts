import { defineConfig } from "vite";

// Configuration Vite adaptée à Tauri : chemins relatifs, port fixe,
// on n'efface pas l'écran pour laisser voir les logs Rust.
export default defineConfig({
  base: "./",
  clearScreen: false,
  server: {
    port: 5173,
    strictPort: true,
  },
  build: {
    outDir: "dist",
    target: "esnext",
    emptyOutDir: true,
  },
});
