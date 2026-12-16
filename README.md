# Barbeiro Dorminhoco — Rust e threads

Projeto didático que simula uma barbearia com:
- 1 barbeiro (uma thread);
- 1 cadeira de barbeiro (um cliente em atendimento);
- N cadeiras de espera (fila limitada);
- clientes executados em threads independentes.

## Arquivos
- `src/main.rs`: implementação completa.
- `Cargo.toml`: configuração do projeto.
- `Dockerfile`: compilação multi-stage e execução em container.
- `saida-exemplo.txt`: exemplo ilustrativo de saída.

## Executar localmente

Com Rust e Cargo instalados, na pasta do projeto:

```bash
cargo run
```

## Executar com Docker

```bash
docker build -t barbeiro-dorminhoco .
docker run --rm barbeiro-dorminhoco
```

## Ajustar a simulação

No início de `main`, altere:
- `waiting_chairs`: quantidade de cadeiras de espera;
- `total_customers`: quantidade de clientes criados.

O tempo do corte está simulado por `thread::sleep` na função `barber`.

## Observação sobre a saída

A ordem exata das mensagens pode variar, pois as threads concorrem pela execução.
O arquivo `saida-exemplo.txt` mostra um exemplo de comportamento, não uma transcrição
garantida de toda execução.
