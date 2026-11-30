#!/bin/sh
# Renders packaging/icons/kinoteka.svg into the PNGs and the ICO the packages
# use. Run by hand after changing the SVG, and commit the results.
#
#   scripts/render-icons.sh
#
# Needs rsvg-convert (librsvg2-tools) and ImageMagick 7 (magick).
set -eu

cd "$(dirname "$0")/../packaging/icons"

# Desktop icon sizes (hicolor, ICO) and the MSIX logos (44, 50, 150).
for size in 16 32 44 48 50 64 128 150 256; do
    rsvg-convert -w "$size" -h "$size" kinoteka.svg -o "kinoteka-$size.png"
done

# The Windows icon: every desktop size in one file.
magick kinoteka-16.png kinoteka-32.png kinoteka-48.png kinoteka-64.png \
    kinoteka-128.png kinoteka-256.png kinoteka.ico

echo "Rendered $(pwd)."
