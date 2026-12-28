#!/usr/bin/env bash
# Rebuilds the font subsets in assets/fonts from the Google Fonts sources. Needs curl and uv.
set -euo pipefail
cd "$(dirname "$0")/.."

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
source=https://raw.githubusercontent.com/google/fonts/main/ofl
out=assets/fonts

fetch() { curl --fail --silent --show-error --location --output "$work/$1" "$source/$2"; }
fonttools() { uvx --quiet --from 'fonttools[woff]==4.60.1' fonttools "$@"; }

fetch caprasimo.ttf caprasimo/Caprasimo-Regular.ttf
fetch rubik.ttf 'rubik/Rubik%5Bwght%5D.ttf'
fetch OFL-Caprasimo.txt caprasimo/OFL.txt
fetch OFL-Rubik.txt rubik/OFL.txt
cp "$work"/OFL-*.txt "$out"

fonttools varLib.instancer "$work/rubik.ttf" wght=400:800 --output "$work/rubik-w.ttf"
cp "$work/caprasimo.ttf" "$work/caprasimo-w.ttf"

latin='U+0020-007E,U+00A0-00FF,U+0152,U+0153,U+2013,U+2014,U+2018,U+2019,U+201C,U+201D,U+2026,U+2190-2193,U+2212,U+2605'
for name in caprasimo rubik; do
  fonttools subset "$work/$name-w.ttf" --unicodes="$latin" --layout-features='kern,liga,mark,mkmk,tnum,lnum' \
    --flavor=woff2 --output-file="$out/$name.woff2"
done
ls -l "$out"
