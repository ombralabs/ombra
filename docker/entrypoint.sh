#!/usr/bin/env bash
set -euo pipefail

if [ "$#" -eq 0 ]; then
  set -- python /opt/ombra/stealth_check.py --no-sandbox
fi

case "${OMBRA_XVFB:-0}" in
  1|true|TRUE|yes|YES)
    DISPLAY_NUM="${OMBRA_DISPLAY_NUM:-99}"
    export DISPLAY=":${DISPLAY_NUM}"
    rm -f "/tmp/.X${DISPLAY_NUM}-lock" "/tmp/.X11-unix/X${DISPLAY_NUM}"
    Xvfb "${DISPLAY}" -screen 0 "${OMBRA_XVFB_SCREEN:-1920x1080x24}" -nolisten tcp -ac >/dev/null 2>&1 &
    XVFB_PID=$!
    cleanup() {
      kill "${XVFB_PID}" >/dev/null 2>&1 || true
      wait "${XVFB_PID}" >/dev/null 2>&1 || true
    }
    trap cleanup EXIT INT TERM
    for _ in $(seq 1 50); do
      if [ -S "/tmp/.X11-unix/X${DISPLAY_NUM}" ]; then
        break
      fi
      if ! kill -0 "${XVFB_PID}" 2>/dev/null; then
        echo "Xvfb exited unexpectedly." >&2
        exit 1
      fi
      sleep 0.1
    done
    if [ ! -S "/tmp/.X11-unix/X${DISPLAY_NUM}" ]; then
      echo "Timed out waiting for Xvfb socket /tmp/.X11-unix/X${DISPLAY_NUM}." >&2
      exit 1
    fi
    set +e
    "$@"
    STATUS=$?
    set -e
    exit "${STATUS}"
    ;;
  *)
    exec "$@"
    ;;
esac
