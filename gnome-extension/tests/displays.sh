#!/bin/sh
set -eu

HERE=$(cd "$(dirname "$0")" && pwd)
failed=0

run() {
    monitors=$1
    cases=$2
    echo "== $monitors${3:+ $3}"
    out=$(env ${3:-} RAYSHOT_SOAK_SUITE=displays RAYSHOT_SOAK_MONITORS="$monitors" RAYSHOT_SOAK_CASES="$cases" \
        "$HERE/soak.sh" 0 0 2>&1) || failed=1
    printf '%s\n' "$out" | grep -v '^skip' || true
}

run "1920x1080 1920x1080" plain,scale2,fractional,mixed,left,vertical,portrait,fullscreen,russian,spam,text-enter,text-escape,shape-enter,rebound,zoom-export,zoom-draw,zoom-pan,zoom-middle,zoom-seam,lens-export,lens-draw,lens-grip,text-lines,lens-text,edit-keys,wheel-key,wheel-typing,blind-mixed,blind-fractional,blind-vertical,blind-left,blind-portrait
run "3840x2160 1920x1080" mixed,plain
run "3840x2160 2560x1440" mixed,blind-mixed
run "5120x1440" plain,scale2
run "1920x1080" too-large RAYSHOT_TEST_MAX_TEXTURE=1024

exit "$failed"
