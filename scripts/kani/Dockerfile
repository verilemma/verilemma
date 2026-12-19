# Build with this Dockerfile as stdin and no repository build context.
FROM rust:1.95.0-trixie
RUN apt-get update && apt-get install -y --no-install-recommends python3 ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --gid 10001 verifier && useradd --uid 10001 --gid 10001 --create-home verifier
ENV HOME=/home/verifier KANI_HOME=/opt/kani
ARG KANI_VERSION
RUN test -n "$KANI_VERSION" \
    && cargo install --locked kani-verifier --version "=$KANI_VERSION" \
    && cargo kani setup \
    && cargo kani --version \
    && chmod -R a+rX "$KANI_HOME"
USER 10001:10001
WORKDIR /tmp
