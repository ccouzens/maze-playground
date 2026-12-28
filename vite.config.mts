import { resolve } from "node:path";
import { defineConfig } from "vite";

export default defineConfig(({ mode }) => {
  const isPlayground = mode === "playground";
  const isFirstBuildTarget = !isPlayground;

  return {
    base: "",
    plugins: [
      {
        name: "minify-html",
        transformIndexHtml: {
          order: "post",
          handler: (html) =>
            html
              .replace(/>\s+</g, "><")
              .replace(/\s{2,}/g, " ")
              .trim(),
        },
      },
    ],
    build: {
      modulePreload: false,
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
      // Safari 27.3 shipped unprefixed user-select; omit it here until
      // Lightning CSS updates its compat table so -webkit-user-select isn't emitted.
      cssTarget: ["chrome159", "firefox162"],
    },
  };
});
