FROM ubuntu:26.04

RUN apt-get update -y && apt-get install -y --no-install-recommends \
    build-essential meson ninja-build binutils \
    zsh valgrind gdb curl clang git ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /workspaces/ft_nm