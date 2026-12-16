# ARA 258 — Torcedores Conectados

![Demonstração do ARA 258](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="Logo: faixa de torcida vermelha e branca sobre preto">

**Comunidades de fãs com respeito e festa — o mural da torcida que se modera pelo exemplo.**

O ARA 258 organiza a comunidade da sua torcida (do bairro, da escola, do
time amador): lê o mural em JSONL, classifica cada recado localmente em
**festa**, **respeito**, **neutra** ou **atenção**, calcula o **índice de
respeito**, monta o **ranking de quem anima sem ofender** e a **agenda da
festa**, sempre ao lado do **código de respeito**. Em Rust, só biblioteca
padrão, zero crates: nada sai da sua máquina, e segredos na entrada são
mascarados (`••••`). Sem escudo real — as cores são só preto, vermelho e
branco pontuais, e a torcida do exemplo é fictícia.

## O que ele faz

- **Classificação local do mural** — termos de festa/apoio, de respeito/
  acolhimento e de atenção (xingamento, briga, ameaça); atenção vence
  qualquer outra categoria. É um filtro simples e transparente, não um
  juiz: a palavra final é da moderação humana.
- **Índice de respeito** — percentual de recados fora da categoria atenção.
- **Ranking** — curtidas + bônus por recado de festa/respeito, penalidade
  por recado de atenção.
- **Agenda da festa** ordenada por data e **código de respeito** em destaque.
- **Página local** preta com vermelho/branco, mural em cartões com selo de
  categoria, números grandes e pílulas de navegação.

## Demonstração (valores conferidos)

```console
$ ./bin/ara258 demo
ARA 258 · Torcedores Conectados — Torcida do Bairro Unido (fictícia)
Índice de respeito do mural: 83% (6 mensagens: 2 de festa, 2 de respeito, 1 neutras, 1 pedem atenção)
...
Quem anima com respeito (ranking):
  Marta (fictícia): 83 pontos
  Paulo (fictício): 40 pontos
```

Demo 100% offline, dados fictícios fixos (referência 2026-12-16).

![Interface: mural da torcida e código de respeito](assets/print.png)

![Gráfico da demo](assets/grafico.svg)

## Como rodar

Pré-requisito: Rust (cargo). Sem dependências externas.

```bash
./bin/ara258 demo                           # demo fictícia offline
./bin/ara258 analisar exemplo/torcida.jsonl # seu mural (mesmo formato)
./bin/ara258 grafico assets/grafico.svg     # regenera o gráfico
./bin/ara258 serve                          # http://127.0.0.1:2580
./bin/ara258 --version
make check                                  # testes + diff do gráfico
```

Formato JSONL, uma linha por item: `{"tipo":"comunidade","nome":...}`,
`{"tipo":"mensagem","autor":...,"texto":...,"curtidas":N}` e
`{"tipo":"evento","titulo":...,"data":"AAAA-MM-DD","local":...}`.
Veja `exemplo/torcida.jsonl`.

## API local

- `GET /api/health` → `{"ok":true,"agente":"ara258","porta":2580}`
- `GET /api/demo` → análise da demo em JSON
- `POST /api/analisar` → corpo em JSONL, devolve mural classificado,
  índice, ranking, agenda, código de respeito e alertas

O servidor escuta **somente em 127.0.0.1:2580**. Sem telemetria, sem CDN.

## Testes

```bash
cargo test
```

Cobrem classificação, índice/ranking/agenda da demo, mascaramento,
entrada inválida, determinismo do gráfico/JSON e o servidor
(health, demo, POST e página).

## Privacidade e ressalva

Tudo roda na sua máquina; nenhum recado é enviado a rede social alguma.
A classificação é por lista de termos — útil para triagem, mas **não
substitui moderação humana** nem apaga nada sozinha. Não coloque dados
pessoais de terceiros no mural.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
