# ARA 714 · Monitor de Uptime

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo ARA 714">

**A torre de vigia dos seus serviços: disponibilidade, latência e incidentes de 24h, sino a sino.**

Ferramenta local e privada da família ARA (Engenharia & Qualidade). Nada sai da sua máquina: só a stdlib do Rust, sem crates externas. A análise é sobre checks que você registra (CSV local) — nenhum alvo externo é sondado pela demo/testes.

## O que faz

- Lê CSV de checks `timestamp,alvo,ok,latencia_ms,status` e agrupa por alvo.
- Calcula uptime %, latência média/p95 (nearest-rank)/máxima só dos checks ok.
- Detecta incidentes (sequências de falhas), maior incidente e MTTR pelo intervalo entre checks.
- Orçamento de erro para uma meta de SLO (negativo = estourado).
- Interface web em forma de torre de vigia costeira, com feixe varrendo e sinos por alvo.

## Demonstração (valores conferidos)

Turno fixo de 24h, check a cada 5 min (**288/alvo**), meta 99,00%:

- **api: 286/288 ok · uptime 99,31% · média 159,5 ms · p95 222,0 ms · 2 incidentes · orçamento de erro +30,6%**
- **site: 283/288 ok · uptime 98,26% · média 268,9 ms · p95 369,0 ms · 3 incidentes (maior: 3 checks) · MTTR 8,3 min · orçamento estourado**

```bash
./bin/ara714 demo
./bin/ara714 analisar exemplo/checks.csv --meta 99.0
```

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Como rodar

```bash
cargo build --release
./bin/ara714 demo
./bin/ara714 grafico assets/grafico.svg
./bin/ara714 serve          # http://127.0.0.1:7140/
make test                   # cargo test
```

## API JSON (só 127.0.0.1:7140)

- `GET /api/health` — `{ok, agente, porta}`
- `GET /api/demo` — estatísticas da demo por alvo
- `POST /api/analisar` — `{csv}` → estatísticas por alvo

## Privacidade

Tudo roda localmente; o servidor escuta apenas em `127.0.0.1:7140` e nenhum check sai da máquina.

## Licença

MIT © 2026 allyxzs — ver [LICENSE](LICENSE).
