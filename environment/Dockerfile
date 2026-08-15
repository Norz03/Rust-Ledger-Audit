FROM rust:1.80-slim-bookworm@sha256:8b0ec3d274579c8fbc4e7fcfbce3cdcf2f1cbf4f32a76f27b9efb8b28a2a893c

WORKDIR /app

# Install Node.js, python3, tmux, and asciinema (required by agent runtime)
RUN apt-get update \
    && apt-get install -y --no-install-recommends \
       asciinema \
       ca-certificates \
       git \
       tmux \
       curl \
       python3 \
       python3-pip \
       python3-venv \
       nodejs \
       npm \
    && npm install -g pnpm \
    && rm -rf /var/lib/apt/lists/*

# Install uv for fast offline venv management for the verifier
COPY --from=ghcr.io/astral-sh/uv:0.6.14 /uv /usr/local/bin/uv

# Copy environment files (ensure tests/ and solution/ are excluded via .dockerignore)
COPY . /app/

# Pre-build Rust dependencies offline to save runtime execution speed
RUN cargo build

# Pre-build Python verifier environment (offline isolation)
RUN uv venv /opt/verifier-venv --python=python3 \
    && /opt/verifier-venv/bin/pip install --no-cache-dir pytest==8.3.2 pytest-json-ctrf==0.1.1