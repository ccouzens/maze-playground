set -ex

turbo build

VERSION="$(git rev-parse HEAD)"

node build_and_release/compress.mts

cp dist-upload/index.html "dist-upload/game-${VERSION}.html"
cp dist-upload/index.html "dist-upload/game.html"
cp dist-upload/rendering-playground.html "dist-upload/rendering-playground-${VERSION}.html"

ls -- dist-upload

gcloud storage cp \
  --content-type="text/plain" \
  --content-encoding="br" \
  dist-upload/assets/*.glsl \
  dist-upload/assets/*.wgsl \
  gs://maze-playground/assets/

gcloud storage cp \
  --content-type="application/json" \
  --content-encoding="br" \
  dist-upload/assets/*.js.map \
  gs://maze-playground/assets/

gcloud storage cp \
  --content-type="application/wasm" \
  --content-encoding="br" \
  dist-upload/assets/*.wasm \
  gs://maze-playground/assets/

gcloud storage cp \
  --content-type="text/javascript" \
  --content-encoding="br" \
  dist-upload/assets/*.js \
  gs://maze-playground/assets/

gcloud storage cp \
  --content-type="text/css" \
  --content-encoding="br" \
  dist-upload/assets/*.css \
  gs://maze-playground/assets/

gcloud storage cp \
  --content-type="application/json" \
  --content-encoding="br" \
  dist-upload/*.json \
  gs://maze-playground/

gcloud storage cp \
  --content-type="image/svg+xml" \
  --content-encoding="br" \
  dist-upload/*.svg \
  gs://maze-playground/

gcloud storage cp \
  dist-upload/*.png \
  gs://maze-playground/

gcloud storage cp \
  --content-type="text/html" \
  --content-encoding="br" \
  dist-upload/*.html \
  gs://maze-playground/
