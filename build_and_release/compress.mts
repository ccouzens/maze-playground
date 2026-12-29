import {
  copyFile,
  mkdir,
  readdir,
  readFile,
  rm,
  writeFile,
} from "node:fs/promises";
import { extname, join, relative } from "node:path";
import { promisify } from "node:util";
import { brotliCompress, constants } from "node:zlib";

const compress = promisify(brotliCompress);

const srcDir = "dist";
const outDir = "dist-upload";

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
      const dest = join(outDir, relative(srcDir, full));
      if (entry.isDirectory()) {
        await mkdir(dest, { recursive: true });
        await walk(full);
      } else if (compressExts.has(extname(entry.name))) {
        const input = await readFile(full);
        const output = await compress(input, {
          params: {
            [constants.BROTLI_PARAM_QUALITY]: constants.BROTLI_MAX_QUALITY,
          },
        });
        await writeFile(dest, output);
      } else {
        await copyFile(full, dest);
      }
    }),
  );
}

await rm(outDir, { recursive: true, force: true });
await mkdir(outDir, { recursive: true });
await walk(srcDir);
