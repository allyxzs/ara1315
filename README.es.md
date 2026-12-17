![demo](assets/demo.gif)

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

# ![logo](assets/logo.svg) ARA 1315 · Curador de Archivos Personales

> Una caja de recuerdos con ojo de curador: selecciona lo que cuenta la historia, contextualiza por década y tema y marca lo que pide preservación o revisión de privacidad.

Interfaz en inglés (predeterminado), portugués y español — usa el selector EN/PT/ES; tu preferencia se guarda en localStorage.

## Qué hace

El Curador de Arquivos Pessoais ("seleciona e contextualiza acervos de arquivos pessoais") puntúa cada pieza de un archivo personal por significado, edad, estado y etiquetas, selecciona un conjunto narrativo, agrupa la caja por década/tipo/etiqueta y marca la urgencia de preservación y las piezas a revisar antes de compartir.

- Puntuación de selección transparente (significado, edad, estado, etiquetas) con seleccionadas y reserva
- Grupos de contexto por década, tipo y etiqueta
- Urgencia de preservación por pieza (digitalizar ya / estabilizar / monitorear / estable)
- Marca de privacidad: piezas familiares/privadas para revisar antes de compartir; interfaz caja de recuerdos trilingüe (EN predeterminado / PT / ES), rosa antiguo

## Demo determinista (sin conexión, datos ficticios, fecha de referencia 2026-12-17)

```bash
./bin/ara1315 demo
```

```text
ARA 1315 — Personal Archive Curator (demo, 2026-12-17)
- Cartas da avó Lina           1958 score  79 stabilize     review [family, migration]
- Caderno de receitas da mãe   1974 score  72 monitor       [food, family]
- Foto do quintal, 1962        1962 score  71 digitize-now  review [family, house]
- Diário de viagem             1987 score  69 stable        review [travel, youth]
- Mapa desenhado do sítio      1970 score  61 stabilize     review [house, land]
  reserve Certificado de datilografia 1981 score  57 stable
  reserve Fita da festa de 80 anos 2003 score  56 stabilize
  reserve Ingresso de cinema     1995 score  49 stable
8 items · 5 selected · 1 digitize-now · 5 review-before-sharing · decades 1950s:1 1960s:1 1970s:2 1980s:2 1990s:1 2000s:1
```

## Interfaz

![print](assets/print.png)

## Gráfico generado por el propio código

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

```bash
./bin/ara1315 demo
./bin/ara1315 curate exemplo/acervo.json
./bin/ara1315 grafico assets/grafico.svg
./bin/ara1315 serve
./bin/ara1315 --version
```

Luego abre http://127.0.0.1:13150 — solo local, sin red externa, sin telemetría, cero dependencias (solo biblioteca estándar).

## API local

- `GET /api/health` → `{"ok":true,"agente":"ara1315","porta":13150}`
- `GET /api/demo` → la curaduría de la demo determinista en JSON
- `POST /api/curate` → cura tu archivo `{items:[...], select:N}`

## Pruebas

```bash
cargo test
make check
```

Puntuación, selección, agrupación, lectura de JSON, determinismo del gráfico y los tres diccionarios i18n (mismas claves) y los tres README enlazados.

## Privacidad

Todo se ejecuta en tu máquina. Ningún dato sale de ella; sin cuentas, rastreadores ni llamadas externas. Tus archivos solo se leen cuando los pasas por la línea de comandos o los pegas en la página.

## Límites honestos

Organizador local sobre metadatos que aportas — nunca abre tus archivos reales. Las notas son heurísticas, no valoración archivística: las decisiones de preservación y de compartir, sobre todo material familiar sensible, siguen siendo tuyas (y de tu familia). No sustituye a archiveros ni conservadores.

## Licencia

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
