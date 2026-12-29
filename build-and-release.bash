set -ex

turbo build

VERSION="$(git rev-parse HEAD)"

cp dist/index.html "dist/game-${VERSION}.html"
cp dist/index.html "dist/game.html"
cp dist/rendering-playground.html "dist/rendering-playground-${VERSION}.html"

ls -- dist

node build_and_release/compress.mts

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
