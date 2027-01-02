#!/usr/bin/env bash
set -euo pipefail

if [ "$#" -eq 0 ]; then
  set -- python /opt/ombra/stealth_check.py --no-sandbox
fi

case "${OMBRA_XVFB:-0}" in
  1|true|TRUE|yes|YES)
    exec xvfb-run --auto-servernum --server-args="-screen 0 ${OMBRA_XVFB_SCREEN:-1920x1080x24}" "$@"
    ;;
  *)
    exec "$@"
    ;;
esac
