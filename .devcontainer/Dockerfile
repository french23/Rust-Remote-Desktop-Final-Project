# Start with Ubuntu 22.04
FROM ubuntu:22.04

LABEL maintainer="Jon LaBelle <https://jonlabelle.com>"
LABEL description="A Docker image with various network tools pre-installed."

# Set arguments and environment for Rust
ARG RUST_VERSION=1.86.0
ENV RUSTUP_HOME=/usr/local/rustup \
    CARGO_HOME=/usr/local/cargo \
    PATH=/usr/local/cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin \
    RUST_VERSION=${RUST_VERSION}

# Silence prompt about wireshark permissions
RUN echo "wireshark-common wireshark-common/install-setuid boolean true" | debconf-set-selections

# Install lots of networking tools
RUN apt-get update && \
    DEBIAN_FRONTEND=noninteractive apt-get -y install tshark > /dev/null && \
    apt-get -y --force-yes install \
        apache2-utils \
        bash \
        bash-completion \
        ca-certificates \
        coreutils \
        curl \
        findutils \
        fping \
        git \
        ipcalc \
        iperf \
        iproute2 \
        jq \
        masscan \
        mtr \
        net-tools \
        netcat-openbsd \
        nftables \
        ngrep \
        nload \
        nmap \
        openssh-client \
        openssl \
        procps \
        socat \
        speedtest-cli \
        tcpdump \
        tcptraceroute \
        wget \
        python3 \
        telnetd && \
    echo 'export PS1="[network-tools]\\$ "' >> /root/.bash_profile

# Install build tools (like GCC)
RUN apt-get install -y \
    ca-certificates \
    gcc

# Install rustup and set Rust version
RUN set -eux; \
    dpkgArch="$(dpkg --print-architecture)"; \
    case "${dpkgArch##*-}" in \
        amd64) rustArch='x86_64-unknown-linux-gnu'; rustupSha256='6aeece6993e902708983b209d04c0d1dbb14ebb405ddb87def578d41f920f56d' ;; \
        *) echo >&2 "unsupported architecture: ${dpkgArch}"; exit 1 ;; \
    esac; \
    url="https://static.rust-lang.org/rustup/archive/1.27.1/${rustArch}/rustup-init"; \
    wget "$url"; \
    echo "${rustupSha256} *rustup-init" | sha256sum -c -; \
    chmod +x rustup-init; \
    ./rustup-init -y --no-modify-path --profile minimal --default-toolchain $RUST_VERSION --default-host ${rustArch}; \
    rm rustup-init; \
    chmod -R a+w $RUSTUP_HOME $CARGO_HOME; \
    rustup --version; \
    cargo --version; \
    rustc --version

CMD ["/bin/bash"]
