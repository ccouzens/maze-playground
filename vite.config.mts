import { resolve } from "node:path";
import { defineConfig } from "vite";

export default defineConfig(({ mode }) => {
  const isPlayground = mode === "playground";

  return {
    base: "",
    build: {
      sourcemap: true,
      assetsInlineLimit: 0,
      emptyOutDir: !isPlayground,
      copyPublicDir: !isPlayground,
      rolldownOptions: {
        input: isPlayground
          ? resolve(import.meta.dirname, "rendering-playground.html")
          : resolve(import.meta.dirname, "index.html"),
      },
      target: ["chrome157", "firefox160", "safari27.2"],
    },
  };
});
