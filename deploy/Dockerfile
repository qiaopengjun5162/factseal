# factseal-server 镜像（多阶段构建；默认编译含 pg feature 以同时支持 sqlite/postgres）。
# 注意：构建需联网拉取 crates（运行期断网可跑）。
# 工具链下限：传递依赖 ar_archive_writer 0.5.x 要求 edition2024（Rust/Cargo >= 1.85）；
# 这里与仓库实际工具链对齐到 1.100，避免镜像内构建因旧 Cargo 直接失败。
FROM rust:1.100-slim AS build
WORKDIR /app
COPY . .
RUN cargo build --release --locked -p factseal-service --features pg --bin factseal-server

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
COPY --from=build /app/target/release/factseal-server /usr/local/bin/factseal-server
COPY --from=build /app/crates/service/migrations /opt/factseal/migrations
ENV FACTSEAL_ADDR=0.0.0.0:8099
ENV FACTSEAL_MIGRATIONS_DIR=/opt/factseal/migrations
EXPOSE 8099
ENTRYPOINT ["factseal-server"]
