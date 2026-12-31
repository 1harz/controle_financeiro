# 1) Site em React
FROM node:22-alpine AS web
WORKDIR /web
COPY frontend/package*.json ./
RUN npm ci
COPY frontend/ ./
RUN npm run build

# 2) Servidor em Rust
FROM rust:1-bookworm AS server
WORKDIR /src
COPY backend/Cargo.toml backend/Cargo.lock ./
# Compila só as dependências antes, para o cache valer enquanto elas não mudarem.
RUN mkdir src && echo 'fn main() {}' > src/main.rs && cargo build --release --locked && rm -r src
COPY backend/src ./src
RUN touch src/main.rs && cargo build --release --locked

# 3) Imagem final: só o binário e o site. Roda como root porque o volume do painel é criado assim.
FROM gcr.io/distroless/cc-debian12
COPY --from=server /src/target/release/financeiro /app/financeiro
COPY --from=web /web/dist /app/web
ENV PORT=8080 DATABASE_PATH=/data/financeiro.db STATIC_DIR=/app/web
VOLUME /data
EXPOSE 8080
ENTRYPOINT ["/app/financeiro"]
