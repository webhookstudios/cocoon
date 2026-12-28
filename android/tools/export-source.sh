#!/bin/sh
# Copies Cocoon for Android into a checkout of the cocoon repository as android/, with paths
# that fit there (the repository's crates/ is this folder's ../crates/).
# Usage: tools/export-source.sh <checkout>
set -eu
D=$(cd "$(dirname "$0")/.." && pwd)
rm -rf "$1/android"; mkdir "$1/android"
rsync -a --exclude build --exclude target --exclude .gradle --exclude .kotlin --exclude .idea --exclude dist --exclude jniLibs --exclude local.properties --exclude '*.jks' --exclude '*.keystore' --exclude keystore.properties "$D/" "$1/android/"
grep -rlI "\.\./cocoon-rs/" "$1/android" | xargs sed -i "s#\.\./cocoon-rs/#../#g"
