# ---- build stage ----
# ONNX Runtime 预编译静态库需要较新的 glibc / libstdc++，bookworm 会出现
# __isoc23_strtoll 与 std::__cxx11 符号缺失；使用 trixie 构建与运行。
FROM rust:1-trixie AS build
RUN apt-get update && apt-get install -y --no-install-recommends \
    build-essential pkg-config ca-certificates \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY . .
RUN cargo build --release

# ---- runtime stage ----
FROM debian:trixie-slim
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates ffmpeg libstdc++6 libgomp1 \
    && rm -rf /var/lib/apt/lists/*

COPY --from=build /app/target/release/tv-guard /usr/local/bin/tv-guard
COPY config.docker.toml /data/config.toml
COPY models /data/models
COPY assets /data/assets
COPY docs /data/docs
COPY README.md LICENSE /data/

VOLUME ["/data"]
EXPOSE 47831

# Headless only: RTSP/Mock, no audio device, no USB camera, no Windows service.
ENTRYPOINT ["/usr/local/bin/tv-guard"]
CMD ["run", "--config", "/data/config.toml"]
