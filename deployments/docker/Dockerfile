FROM rust:1-bookworm AS builder
WORKDIR /src
COPY . .
RUN cargo build --release -p sdkwork-api-mail-standalone-gateway

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY database /app/database
COPY etc/oem /app/etc/oem
ENV SDKWORK_MAIL_APP_ROOT=/app
COPY --from=builder /src/target/release/sdkwork-api-mail-standalone-gateway /usr/local/bin/sdkwork-api-mail-standalone-gateway
ENV SDKWORK_MAIL_APPLICATION_PUBLIC_INGRESS_BIND=0.0.0.0:18090
EXPOSE 18090
CMD ["sdkwork-api-mail-standalone-gateway"]
