# Etapa de compilação
FROM rust:1-slim AS builder
WORKDIR /app

COPY Cargo.toml ./
COPY src ./src

RUN cargo build --release

# Etapa de execução: imagem menor, contendo apenas o executável
FROM debian:bookworm-slim
WORKDIR /app

COPY --from=builder /app/target/release/barbeiro-dorminhoco ./barbeiro-dorminhoco

CMD ["./barbeiro-dorminhoco"]
