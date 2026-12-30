#!/bin/bash
# Makes the Docker image for build.sh: an image with gcc 15 for AmigaOS 4, with the clib4 SDK that is in clib4.lha on OS4Depot.
#   amiga/sdk-image.sh <clib4.lha> [<image with gcc 15 and any clib4>]
# Parts of clib4 are linked into each program, and they write into the data of clib4.library. So the SDK has to be from the same
# release as the library that users have. Another build can have the same version number and other data.
set -euo pipefail
LHA=$(readlink -f "$1"); FROM=${2:-clib4-dev:os4-gcc15}; IMAGE=alpaca-os4:clib4-os4depot-2.6; SDK=/opt/ppc-amigaos/ppc-amigaos/SDK/clib4
echo "92f2c0673afe1c45b8333ce334beb87b58b165c1fc0331dfe077c9363e75d014  $LHA" | sha256sum -c -      # the archive of 28 December 2026
W=$(mktemp -d); trap 'rm -rf "$W"' EXIT
bsdtar -xf "$LHA" -C "$W" clib4/include clib4/lib
printf 'FROM %s\nRUN rm -rf %s/include %s/lib %s/clib4.library*\nCOPY clib4 %s\n' "$FROM" $SDK $SDK $SDK $SDK > "$W/Dockerfile"
docker build -q -t "$IMAGE" "$W"
