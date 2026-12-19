# factseal-server 镜像（多阶段构建；默认编译含 pg feature 以同时支持 sqlite/postgres）。
# 注意：构建需联网拉取 crates（运行期断网可跑）。
FROM rust:1.83-slim AS build
WORKDIR /app
COPY . .
RUN cargo build --release -p factseal-service --features pg --bin factseal-server

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
COPY --from=build /app/target/release/factseal-server /usr/local/bin/factseal-server
ENV FACTSEAL_ADDR=0.0.0.0:8099
EXPOSE 8099
ENTRYPOINT ["factseal-server"]
