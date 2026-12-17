![demo](assets/demo.gif)

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

# ![logo](assets/logo.svg) ARA 1315 · Curador de Arquivos Pessoais

> Uma caixa de memórias com olhar de curador: selecione o que conta a história, contextualize por década e tema e sinalize o que pede preservação ou revisão de privacidade.

Interface em inglês (padrão), português e espanhol — use o seletor EN/PT/ES; a preferência fica salva no localStorage.

## O que faz

O Curador de Arquivos Pessoais ("seleciona e contextualiza acervos de arquivos pessoais") pontua cada item de um arquivo pessoal por significado, idade, estado e etiquetas, seleciona um conjunto narrativo, agrupa a caixa por década/tipo/etiqueta e sinaliza urgência de preservação e itens para revisar antes de compartilhar.

- Pontuação de seleção transparente (significado, idade, estado, etiquetas) com selecionados e reserva
- Grupos de contexto por década, tipo e etiqueta
- Urgência de preservação por item (digitalizar já / estabilizar / monitorar / estável)
- Sinal de privacidade: itens de família/privados marcados para revisar antes de compartilhar; interface caixa de memórias trilíngue (EN padrão / PT / ES), rosa antigo

## Demo determinística (offline, dados fictícios, data de referência 2026-12-17)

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

## Interface

![print](assets/print.png)

## Gráfico gerado pelo próprio código

![grafico](assets/grafico.svg)

## Como rodar

```bash
./bin/ara1315 demo
./bin/ara1315 curate exemplo/acervo.json
./bin/ara1315 grafico assets/grafico.svg
./bin/ara1315 serve
./bin/ara1315 --version
```

Depois abra http://127.0.0.1:13150 — só local, sem rede externa, sem telemetria, zero dependências (só biblioteca padrão).

## API local

- `GET /api/health` → `{"ok":true,"agente":"ara1315","porta":13150}`
- `GET /api/demo` → a curadoria da demo determinística em JSON
- `POST /api/curate` → cura seu arquivo `{items:[...], select:N}`

## Testes

```bash
cargo test
make check
```

Pontuação, seleção, agrupamento, leitura de JSON, determinismo do gráfico e os três dicionários i18n (mesmas chaves) e os três READMEs linkados.

## Privacidade

Tudo roda na sua máquina. Nenhum dado sai dela; sem contas, rastreadores ou chamadas externas. Seus arquivos só são lidos quando você os passa na linha de comando ou cola na página.

## Limites honestos

Organizador local sobre metadados que você fornece — nunca abre seus arquivos de verdade. As notas são heurísticas, não avaliação arquivística: decisões de preservação e compartilhamento, sobretudo de material familiar sensível, continuam suas (e da sua família). Não substitui arquivistas nem conservadores.

## Licença

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
