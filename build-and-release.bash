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
  --content-encoding="br" \
  dist-upload/assets/*.wasm \
  dist-upload/assets/*.js \
  dist-upload/assets/*.css \
  gs://maze-playground/assets/

gcloud storage cp \
  --content-encoding="br" \
  dist-upload/*.json \
  dist-upload/*.svg \
  gs://maze-playground/

gcloud storage cp \
  dist-upload/*.png \
  gs://maze-playground/

gcloud storage cp \
  --content-encoding="br" \
  dist-upload/*.html \
  gs://maze-playground/
