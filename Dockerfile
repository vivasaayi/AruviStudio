FROM node:22-bookworm-slim AS frontend
WORKDIR /build
COPY package.json package-lock.json ./
RUN npm ci
COPY index.html tsconfig*.json vite.config.ts ./
COPY src ./src
COPY src-tauri/resources/workflow-topology.json ./src-tauri/resources/workflow-topology.json
COPY src-tauri/resources/product_docs_styles.json ./src-tauri/resources/product_docs_styles.json
RUN npm run build

FROM rust:1-bookworm AS build
RUN apt-get update && apt-get install -y --no-install-recommends \
    build-essential pkg-config libssl-dev libgtk-3-dev \
    libayatana-appindicator3-dev librsvg2-dev libwebkit2gtk-4.1-dev \
    libclang-dev clang cmake && rm -rf /var/lib/apt/lists/*
WORKDIR /build
COPY crates ./crates
COPY vendor ./vendor
COPY src-tauri ./src-tauri
COPY docs ./docs
COPY LICENSE NOTICE ./
COPY --from=frontend /build/dist ./dist
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,id=aruvistudio-cargo-target,target=/build/src-tauri/target \
    GGML_NATIVE=OFF cargo build --locked --release --manifest-path src-tauri/Cargo.toml --no-default-features --bin aruvi-studio-server && \
    cp src-tauri/target/release/aruvi-studio-server /tmp/aruvi-studio-server

FROM debian:bookworm-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates git libssl3 libgtk-3-0 libayatana-appindicator3-1 \
    librsvg2-2 libwebkit2gtk-4.1-0 libgomp1 chromium fonts-liberation && \
    rm -rf /var/lib/apt/lists/* && \
    useradd --create-home --uid 10001 aruvi && mkdir -p /data /repositories /pdf-socket && chown aruvi:aruvi /data /repositories /pdf-socket
COPY --from=build /tmp/aruvi-studio-server /usr/local/bin/aruvi-studio-server
COPY --from=frontend /usr/local/bin/node /usr/local/bin/node
COPY --from=frontend /build/node_modules/playwright-core /usr/local/lib/aruvi-pdf/playwright-core
COPY --from=frontend /build/node_modules/monaco-editor/min/vs /usr/local/share/aruvi-monaco/vs
COPY --from=frontend /build/node_modules/monaco-editor/LICENSE /usr/local/share/aruvi-monaco/LICENSE
COPY --from=frontend /build/node_modules/monaco-editor/ThirdPartyNotices.txt /usr/local/share/aruvi-monaco/ThirdPartyNotices.txt
COPY src-tauri/resources/render-product-book-pdf.cjs src-tauri/resources/product-book-pdf-server.cjs /usr/local/lib/aruvi-pdf/
COPY LICENSE NOTICE src-tauri/resources/UNICODE-3.0.txt /usr/share/doc/aruvi-studio/
USER aruvi
WORKDIR /data
ENV ARUVI_APP_DATA_DIR=/data ARUVI_DB_PATH=/data/aruvi-studio.db \
    ARUVI_WEBHOOK_HOST=0.0.0.0 ARUVI_WEBHOOK_PORT=8787 \
    ARUVI_PDF_NODE=/usr/local/bin/node ARUVI_PDF_BROWSER=/usr/bin/chromium \
    ARUVI_PDF_PLAYWRIGHT_PATH=/usr/local/lib/aruvi-pdf/playwright-core ARUVI_PDF_SANDBOX=1 \
    ARUVI_MONACO_ASSETS_DIR=/usr/local/share/aruvi-monaco/vs
EXPOSE 8787
CMD ["aruvi-studio-server"]
