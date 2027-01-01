import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// base: "./" so the same build runs from the Tauri bundle, a static server, or a
// file:// open during design review.
export default defineConfig({
  plugins: [react()],
  base: "./",
  build: { outDir: "dist", assetsInlineLimit: 0, target: "chrome105" },
});
