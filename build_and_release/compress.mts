import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { extname, join } from "node:path";
import { brotliCompressSync, constants } from "node:zlib";

const compressExts = new Set([
  ".html",
  ".js",
  ".css",
  ".wasm",
  ".json",
  ".svg",
  ".glsl",
  ".wgsl",
  ".map",
]);

function walk(dir: string): void {
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const full = join(dir, entry.name);
    if (entry.isDirectory()) {
      walk(full);
    } else if (compressExts.has(extname(entry.name))) {
      const input = readFileSync(full);
      const output = brotliCompressSync(input, {
        params: {
          [constants.BROTLI_PARAM_QUALITY]: constants.BROTLI_MAX_QUALITY,
        },
      });
      writeFileSync(full, output);
    }
  }
}

walk("dist");
