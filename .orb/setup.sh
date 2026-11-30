#!/usr/bin/env bash
set -euo pipefail

export DEBIAN_FRONTEND=noninteractive

sudo -E apt-get update -y
sudo -E apt-get install -y --no-install-recommends \
    build-essential ninja-build binutils \
    zsh valgrind gdb curl clang git ca-certificates python3-pip

python3 -m pip install meson
python3 -m pip install ninja
