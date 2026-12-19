# ara1967 · French Mother Sauces Notebook

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Os cinco molhos-mãe e seus derivados, escalados para sua panela.**

## O que faz

Um caderno dos cinco molhos-mãe franceses — béchamel, velouté, espagnole, holandês e tomate — com base, cor do roux, tempo de fervura, três derivados clássicos de cada e ingredientes escalados para qualquer volume e riqueza.

## Demo (determinística, offline)

```bash
./bin/ara1967 demo
./bin/ara1967 sauce exemplo/sauce.json
```

```json
{
  "sauce": "bechamel",
  "volume_ml": 1000,
  "base": "milk",
  "roux": "white",
  "ingredients": {
    "milk_ml": 1000,
    "butter_g": 60,
    "flour_g": 60,
    "nutmeg_g": 1,
    "salt_g": 8
  },
  "simmer_min": 20,
  "derivatives": [
    "mornay",
    "soubise",
    "nantua"
  ],
  "warnings": [
    "skin"
  ]
}
```

![Captura de tela](assets/print.png)

Gráfico gerado pela própria ferramenta (`./bin/ara1967 grafico assets/grafico.svg`):

![grafico](assets/grafico.svg)

## Como rodar

```bash
./bin/ara1967 serve        # http://127.0.0.1:19670
./bin/ara1967 --version
make check
```

Depois abra o endereço impresso (só 127.0.0.1). A interface é trilíngue: inglês por padrão, com seletor PT/ES e preferência salva.

## API local

| Endpoint | Descrição |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara1967","porta":19670}` |
| `GET /api/demo` | resultado determinístico da demo |
| `POST /api/sauce` | cálculo principal, corpo JSON como `exemplo/sauce.json` |

Todos os endpoints são JSON local; nada sai da sua máquina.

## Testes

```bash
make check
```

Os testes cobrem os cálculos centrais, validação, determinismo do gráfico, a página trilíngue (mesmas chaves i18n em EN/PT/ES) e os três READMEs.

## Privacidade

Local-first: escuta só em 127.0.0.1, zero dependências, sem CDN, sem telemetria, sem rede externa.

## Limites honestos

As quantidades escalam linearmente de uma referência de um litro; o holandês rende menos que o volume dos ingredientes e deve ficar morno, não quente. Molhos com gema pedem ovos frescos e serviço rápido — na dúvida, refaça. Os tempos supõem fogo brando, não fervura forte.

## Licença

MIT © 2026 allyxzs. Parte da família ARA (19xx — Comida, Sabor & Origens).
