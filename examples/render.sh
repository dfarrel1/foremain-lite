#!/bin/sh
# Render the example SVGs to PNG (2x) and the one-pager to PDF. Needs rsvg-convert (librsvg).
set -e
cd "$(dirname "$0")/../docs/assets"
for f in example-*.svg; do rsvg-convert -z 2 "$f" -o "${f%.svg}.png"; done
rsvg-convert -f pdf example-one-pager.svg -o example-one-pager.pdf
echo "rendered"
