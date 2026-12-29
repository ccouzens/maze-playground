import { readdir, readFile, writeFile } from "node:fs/promises";
import { extname, join } from "node:path";
import { promisify } from "node:util";
import { brotliCompress, constants } from "node:zlib";

const compress = promisify(brotliCompress);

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

async function walk(dir: string): Promise<void> {
  const entries = await readdir(dir, { withFileTypes: true });
  await Promise.all(
    entries.map(async (entry) => {
      const full = join(dir, entry.name);
      if (entry.isDirectory()) {
        await walk(full);
      } else if (compressExts.has(extname(entry.name))) {
        const input = await readFile(full);
        const output = await compress(input, {
          params: {
            [constants.BROTLI_PARAM_QUALITY]: constants.BROTLI_MAX_QUALITY,
          },
        });
        await writeFile(full, output);
      }
    }),
  );
}

await walk("dist");
