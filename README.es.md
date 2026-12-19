# ara1967 · French Mother Sauces Notebook

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Las cinco salsas madre y sus derivadas, escaladas a tu cacerola.**

## Qué hace

Un cuaderno de las cinco salsas madre francesas — bechamel, velouté, espagnole, holandesa y tomate — con base, color del roux, tiempo de hervor, tres derivadas clásicas de cada una e ingredientes escalados a cualquier volumen y riqueza.

## Demo (determinista, sin conexión)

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

![Captura de pantalla](assets/print.png)

Gráfico generado por la propia herramienta (`./bin/ara1967 grafico assets/grafico.svg`):

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

```bash
./bin/ara1967 serve        # http://127.0.0.1:19670
./bin/ara1967 --version
make check
```

Luego abre la dirección impresa (solo 127.0.0.1). La interfaz es trilingüe: inglés por defecto, con selector PT/ES y preferencia guardada.

## API local

| Endpoint | Descripción |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara1967","porta":19670}` |
| `GET /api/demo` | resultado determinista de la demo |
| `POST /api/sauce` | cálculo principal, cuerpo JSON como `exemplo/sauce.json` |

Todos los endpoints son JSON local; nada sale de tu máquina.

## Pruebas

```bash
make check
```

Las pruebas cubren los cálculos centrales, validación, determinismo del gráfico, la página trilingüe (mismas claves i18n en EN/PT/ES) y los tres README.

## Privacidad

Local-first: escucha solo en 127.0.0.1, cero dependencias, sin CDN, sin telemetría, sin red externa.

## Límites honestos

Las cantidades escalan linealmente desde una referencia de un litro; la holandesa rinde menos que el volumen de sus ingredientes y debe mantenerse tibia, no caliente. Las salsas con yema piden huevos frescos y servicio rápido: ante la duda, hazla de nuevo. Los tiempos suponen fuego suave, no hervor fuerte.

## Licencia

MIT © 2026 allyxzs. Parte de la familia ARA (19xx — Comida, Sabor y Orígenes).
