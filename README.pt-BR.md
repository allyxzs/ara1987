# ara1987 · Family Recipe Archive

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Salve a história junto com a receita: quem cozinhava, quando e para quem.**

## O que faz

Audita um arquivo de receitas de família — receitas, quantas têm a história, quantas estão digitalizadas, gerações representadas e o ano da ficha mais antiga (referência 2026) — em porcentagens de cobertura, histórias e digitalizações faltando e uma pontuação de preservação, incentivando entrevistas com quem cozinha há mais tempo e digitalizações antes que o papel desbote.

## Demo (determinística, offline)

```bash
./bin/ara1987 demo
./bin/ara1987 archive exemplo/archive.json
```

```json
{
  "recipes": 64,
  "story_share_pct": 64.1,
  "scan_share_pct": 43.8,
  "missing_stories": 23,
  "missing_scans": 36,
  "generations": 4,
  "oldest_age_years": 64,
  "archive_score": 60.1,
  "warnings": [
    "missing_stories",
    "missing_scans",
    "fragile_oldest"
  ]
}
```

![Print](assets/print.png)

Gráfico gerado pela própria ferramenta (`./bin/ara1987 grafico assets/grafico.svg`):

![grafico](assets/grafico.svg)

## Como rodar

```bash
./bin/ara1987 serve        # http://127.0.0.1:19870
./bin/ara1987 --version
make check
```

Depois abra o endereço impresso (só 127.0.0.1). A interface é trilíngue: inglês padrão, com seletor PT/ES e preferência salva.

## API local

| Endpoint | Descrição |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara1987","porta":19870}` |
| `GET /api/demo` | resultado da demo determinística |
| `POST /api/archive` | cálculo principal, corpo JSON como `exemplo/archive.json` |

Todos os endpoints são JSON local; nada sai da sua máquina.

## Testes

```bash
make check
```

Os testes cobrem os cálculos do núcleo, validação, determinismo do gráfico, a página trilíngue (mesmas chaves i18n em EN/PT/ES) e os três READMEs.

## Privacidade

Local-first: só escuta em 127.0.0.1, zero dependências, sem CDN, sem telemetria, sem rede externa.

## Limites honestos

Uma auditoria de cobertura, não um backup: não guarda receitas, histórias nem imagens, e uma digitalização num lugar só continua a um incêndio de sumir — guarde cópias em dois lugares. Histórias de família são memória, não história verificada; marque palpites como palpites.

## Licença

MIT © 2026 allyxzs. Parte da família ARA (19xx — Comida, Sabor & Origens).
