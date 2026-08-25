FROM ubuntu:latest
RUN apt-get update && apt-get install -y \
    qemu-user \
    gdb-multiarch \
    --no-install-recommends \
    && rm -rf /var/lib/apt/lists/*
