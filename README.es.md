# ara1987 · Family Recipe Archive

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Salva la historia junto con la receta: quién la cocinaba, cuándo y para quién.**

## Qué hace

Audita un archivo de recetas familiares — recetas, cuántas llevan su historia, cuántas están escaneadas, generaciones representadas y el año de la ficha más antigua (referencia 2026) — en porcentajes de cobertura, historias y escaneos que faltan y una puntuación de preservación, animando a entrevistar a quien cocina desde hace más tiempo y a escanear antes de que el papel se borre.

## Demo (determinista, sin conexión)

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

![Captura](assets/print.png)

Gráfico generado por la propia herramienta (`./bin/ara1987 grafico assets/grafico.svg`):

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

```bash
./bin/ara1987 serve        # http://127.0.0.1:19870
./bin/ara1987 --version
make check
```

Luego abre la dirección impresa (solo 127.0.0.1). La interfaz es trilingüe: inglés por defecto, con selector PT/ES y preferencia guardada.

## API local

| Endpoint | Descripción |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara1987","porta":19870}` |
| `GET /api/demo` | resultado de la demo determinista |
| `POST /api/archive` | cálculo principal, cuerpo JSON como `exemplo/archive.json` |

Todos los endpoints son JSON local; nada sale de tu máquina.

## Pruebas

```bash
make check
```

Las pruebas cubren los cálculos del núcleo, la validación, el determinismo del gráfico, la página trilingüe (mismas claves i18n en EN/PT/ES) y los tres README.

## Privacidad

Local-first: solo escucha en 127.0.0.1, cero dependencias, sin CDN, sin telemetría, sin red externa.

## Límites honestos

Una auditoría de cobertura, no una copia de seguridad: no guarda recetas, historias ni imágenes, y un escaneo en un solo lugar sigue a un incendio de desaparecer — guarda copias en dos lugares. Las historias familiares son memoria, no historia verificada; marca las suposiciones como suposiciones.

## Licencia

MIT © 2026 allyxzs. Parte de la familia ARA (19xx — Comida, Sabor y Orígenes).
