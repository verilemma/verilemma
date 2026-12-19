FROM debian:trixie-slim
RUN apt-get update && apt-get install -y --no-install-recommends python3 ca-certificates curl xz-utils g++ \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --gid 10001 verifier && useradd --uid 10001 --gid 10001 --create-home verifier
COPY provision.py toolchains.json /opt/setup/
RUN python3 -B /opt/setup/provision.py x86_64-unknown-linux-gnu /opt/verilemma
ENV HOME=/home/verifier \
    PATH=/opt/verilemma/kani-0.68.0/bin:/opt/verilemma/toolchain/bin:$PATH \
    LD_LIBRARY_PATH=/opt/verilemma/toolchain/lib
USER 10001:10001
WORKDIR /tmp
RUN cargo kani --version && cbmc --version
