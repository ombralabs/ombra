# syntax=docker/dockerfile:1

FROM python:3.12-slim-bookworm

ARG OMBRA_VERSION=""

LABEL org.opencontainers.image.title="Ombra Stealth Chromium" \
      org.opencontainers.image.description="Open-source stealth Chromium with C++ source-level fingerprint controls, native humanized input, Xvfb, and Python Playwright SDK." \
      org.opencontainers.image.url="https://ombrabrowser.dev" \
      org.opencontainers.image.source="https://github.com/ombralabs/ombra" \
      org.opencontainers.image.licenses="AGPL-3.0-only"

ENV DEBIAN_FRONTEND=noninteractive \
    PYTHONUNBUFFERED=1 \
    PIP_NO_CACHE_DIR=1 \
    OMBRA_CACHE_DIR=/opt/ombra \
    OMBRA_AUTO_UPDATE=false \
    OMBRA_XVFB=0 \
    OMBRA_XVFB_SCREEN=1920x1080x24

# System runtime dependencies: Xvfb for headed mode, xz for Linux engine archives,
# baseline emoji/CJK fonts for canvas/font-enumeration coherence.
RUN apt-get update && apt-get install -y --no-install-recommends \
      ca-certificates \
      fontconfig \
      fonts-freefont-ttf \
      fonts-ipafont-gothic \
      fonts-noto-color-emoji \
      fonts-tlwg-loma-otf \
      fonts-unifont \
      fonts-wqy-zenhei \
      libatomic1 \
      xauth \
      xvfb \
      xz-utils \
    && fc-cache -f \
    && rm -rf /var/lib/apt/lists/*

# Install Ombra Python SDK (with GeoIP extras) and Chromium shared library deps.
COPY sdks/python /tmp/ombra-python-sdk
RUN python -m pip install --upgrade pip \
    && python -m pip install "/tmp/ombra-python-sdk[geoip]" \
    && playwright install-deps chromium \
    && rm -rf /tmp/ombra-python-sdk /var/lib/apt/lists/*

# Create non-root runtime user and pre-create engine/profile/X11 directories.
RUN useradd --create-home --shell /bin/bash --uid 10001 ombra \
    && mkdir -p /opt/ombra/profiles /app /tmp/.X11-unix \
    && chmod 1777 /tmp/.X11-unix \
    && chown -R ombra:ombra /opt/ombra /app

COPY --chmod=755 docker/entrypoint.sh /usr/local/bin/ombra-entrypoint
COPY --chmod=755 examples/05-stealth-check/stealth_check.py /opt/ombra/stealth_check.py

USER ombra
WORKDIR /app

# Pre-download and cryptographically verify (Ed25519 + SHA-256) the Ombra engine.
# Optional BuildKit secret `github_token` raises GitHub API rate limits without leaking into image layers.
RUN --mount=type=secret,id=github_token,uid=10001,required=false \
    set -eu; \
    if [ -s /run/secrets/github_token ]; then \
      export OMBRA_GITHUB_TOKEN="$(cat /run/secrets/github_token)"; \
    fi; \
    if [ -n "${OMBRA_VERSION}" ]; then \
      ombrabrowser install --version "${OMBRA_VERSION}"; \
    else \
      ombrabrowser install; \
    fi; \
    ombrabrowser info --quick --json

ENTRYPOINT ["/usr/local/bin/ombra-entrypoint"]
CMD ["python", "/opt/ombra/stealth_check.py", "--no-sandbox"]
