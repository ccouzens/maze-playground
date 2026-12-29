set -ex

turbo build

VERSION="$(git rev-parse HEAD)"

cp dist/index.html "dist/game-${VERSION}.html"
cp dist/index.html "dist/game.html"
cp dist/rendering-playground.html "dist/rendering-playground-${VERSION}.html"

ls -- dist

node -e '
const fs = require("node:fs");
const path = require("node:path");
const zlib = require("node:zlib");

const compressExts = new Set([".html", ".js", ".css", ".wasm", ".json", ".svg", ".glsl", ".wgsl", ".map"]);
function walk(dir) {
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      walk(full);
    } else if (compressExts.has(path.extname(entry.name))) {
      const input = fs.readFileSync(full);
      const output = zlib.brotliCompressSync(input, {
        params: { [zlib.constants.BROTLI_PARAM_QUALITY]: zlib.constants.BROTLI_MAX_QUALITY },
      });
      fs.writeFileSync(full, output);
    }
  }
}
walk("dist");
'

gcloud storage cp \
  --content-type="text/plain" \
  --content-encoding="br" \
  dist/assets/*.glsl \
  dist/assets/*.wgsl \
  gs://maze-playground/assets/

gcloud storage cp \
  --content-type="application/json" \
  --content-encoding="br" \
  dist/assets/*.js.map \
  gs://maze-playground/assets/

gcloud storage cp \
  --content-type="application/wasm" \
  --content-encoding="br" \
  dist/assets/*.wasm \
  gs://maze-playground/assets/

gcloud storage cp \
  --content-type="text/javascript" \
  --content-encoding="br" \
  dist/assets/*.js \
  gs://maze-playground/assets/

gcloud storage cp \
  --content-type="text/css" \
  --content-encoding="br" \
  dist/assets/*.css \
  gs://maze-playground/assets/

gcloud storage cp \
  --content-type="application/json" \
  --content-encoding="br" \
  dist/*.json \
  gs://maze-playground/

gcloud storage cp \
  --content-type="image/svg+xml" \
  --content-encoding="br" \
  dist/*.svg \
  gs://maze-playground/

gcloud storage cp \
  dist/*.png \
  gs://maze-playground/

gcloud storage cp \
  --content-type="text/html" \
  --content-encoding="br" \
  dist/*.html \
  gs://maze-playground/
