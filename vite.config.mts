import { resolve } from "node:path";
import { defineConfig } from "vite";

export default defineConfig(({ mode }) => {
  const isPlayground = mode === "playground";
  const isFirstBuildTarget = !isPlayground;

  return {
    base: "",
    build: {
      sourcemap: true,
      assetsInlineLimit: 0,
      emptyOutDir: isFirstBuildTarget,
      copyPublicDir: isFirstBuildTarget,
      rolldownOptions: {
        input: isPlayground
          ? resolve(import.meta.dirname, "rendering-playground.html")
          : resolve(import.meta.dirname, "index.html"),
      },
      target: ["chrome159", "firefox162", "safari27.3"],
    },
  };
});
