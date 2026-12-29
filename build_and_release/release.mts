import { execFile as execFileCb } from "node:child_process";
import { appendFile, readdir, readFile } from "node:fs/promises";
import { extname, join, posix, relative, sep } from "node:path";
import { promisify } from "node:util";
import { brotliCompress, constants } from "node:zlib";
import { Storage } from "@google-cloud/storage";

const execFile = promisify(execFileCb);
const compress = promisify(brotliCompress);

const bucketName = "maze-playground";
const distDir = "dist";

const contentTypes: ReadonlyArray<readonly [string, string]> = [
  ["manifest.json", "application/manifest+json"],
  [".js.map", "application/json"],
  [".html", "text/html"],
  [".js", "text/javascript"],
  [".css", "text/css"],
  [".wasm", "application/wasm"],
  [".json", "application/json"],
  [".svg", "image/svg+xml"],
  [".png", "image/png"],
  [".glsl", "text/plain"],
  [".wgsl", "text/wgsl"],
];

const skipCompression = new Set([".png"]);

async function listFiles(dir: string): Promise<string[]> {
  const entries = await readdir(dir, { withFileTypes: true });
  const nested = await Promise.all(
    entries.map(async (entry) => {
      const full = join(dir, entry.name);
      return entry.isDirectory() ? listFiles(full) : [full];
    }),
  );
  return nested.flat();
}

const { stdout } = await execFile("git", ["rev-parse", "HEAD"]);
const version = stdout.trim();

const storage = new Storage();
const bucket = storage.bucket(bucketName);

async function upload(
  objectName: string,
  data: Buffer,
  contentType: string,
  compressBody: boolean,
): Promise<void> {
  const body = compressBody
    ? await compress(data, {
        params: {
          [constants.BROTLI_PARAM_QUALITY]: constants.BROTLI_MAX_QUALITY,
        },
      })
    : data;

  await bucket.file(objectName).save(body, {
    resumable: false,
    metadata: {
      contentType,
      ...(compressBody ? { contentEncoding: "br" } : {}),
    },
  });
  console.log(
    `Uploaded ${objectName} (${body.length} B${compressBody ? " br" : ""})`,
  );
}

const files = await listFiles(distDir);

const assetUploads: Array<() => Promise<void>> = [];
const htmlUploads: Array<() => Promise<void>> = [];

const isPreview = process.env.GITHUB_EVENT_NAME === "pull_request";

for (const file of files) {
  const ext = extname(file);
  const objectName = relative(distDir, file).replaceAll(sep, posix.sep);
  const contentType = contentTypes.find(([suffix]) =>
    objectName.endsWith(suffix),
  )?.[1];
  if (!contentType) {
    throw new Error(`Unknown content type for ${file}`);
  }
  const shouldCompress = !skipCompression.has(ext);
  let targets: string[];

  if (objectName === "index.html") {
    targets = isPreview
      ? [`game-${version}.html`]
      : [objectName, `game-${version}.html`, "game.html"];
  } else if (objectName === "rendering-playground.html") {
    targets = isPreview
      ? [`rendering-playground-${version}.html`]
      : [objectName, `rendering-playground-${version}.html`];
  } else {
    targets = [objectName];
  }

  const dataPromise = readFile(file);
  const queue = ext === ".html" ? htmlUploads : assetUploads;
  for (const target of targets) {
    queue.push(async () =>
      upload(target, await dataPromise, contentType, shouldCompress),
    );
  }
}

await Promise.all(assetUploads.map((run) => run()));
await Promise.all(htmlUploads.map((run) => run()));

const summaryPath = process.env.GITHUB_STEP_SUMMARY;
if (summaryPath) {
  const baseUrl = `https://storage.googleapis.com/${bucketName}`;
  await appendFile(
    summaryPath,
    [
      "### Deployed",
      `- [Game (\`${version.slice(0, 7)}\`)](${baseUrl}/game-${version}.html)`,
      `- [Rendering playground (\`${version.slice(0, 7)}\`)](${baseUrl}/rendering-playground-${version}.html)`,
      "",
    ].join("\n"),
  );
}
