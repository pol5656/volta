#!/bin/sh
# Firefox en este sandbox: -headless lo hace salir al instante; MOZ_HEADLESS=1 lo mantiene vivo.
args=""
for a in "$@"; do case "$a" in -headless|-silent) ;; *) args="$args $a";; esac; done
export MOZ_HEADLESS=1 MOZ_DISABLE_CONTENT_SANDBOX=1
exec /usr/bin/firefox $args
