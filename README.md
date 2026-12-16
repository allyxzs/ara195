<p align="center">
  <img src="assets/demo.gif" width="820" alt="Corrente em lima percorrendo a trilha da protoboard escura até o LED acender em âmbar">
</p>

<p align="center">
  <img src="assets/logo.svg" width="96" alt="Símbolo de resistor em zigue-zague verde sobre furos de protoboard">
</p>

<h1 align="center">ARA 195 — Eletrônica do Zero</h1>

<p align="center"><em>Componentes, circuitos e prototipagem — calcule antes de espetar na protoboard.</em></p>

<p align="center">
  <img src="assets/print.png" width="820" alt="Protoboard escura com trilhas verde neon, fonte de 9 V, resistores de 220 e 330 ohms com faixas de cores, paralelo de 1k e LED, ao lado dos cartões de corrente, divisor e resistor do LED">
</p>

> ⚠ **Segurança elétrica, antes de tudo:** trabalhe só com **baixa
> tensão** (pilhas, bateria, USB, até 12 V). **Nunca** ligue
> protótipos direto na tomada (127/220 V) — risco de choque,
> incêndio e dano. Confira polaridade e corrente antes de
> energizar; se algo esquentar, desligue. Este agente é uma
> calculadora educacional de bancada, não um projeto elétrico
> profissional.

O **Eletrônica do Zero** faz as contas dos primeiros circuitos:
**lei de Ohm**, resistores em **série e paralelo**, **divisor de
tensão**, o **resistor certo para o LED** (já arredondado para o
valor comercial da série E12, sempre para cima, para proteger o
LED) e o **código de cores** de 4 faixas nos dois sentidos — ler o
resistor da gaveta e descobrir as faixas do valor que você quer.

É o agente **195** da família ARA **1xx de Fundamentos &
Aprendizado**: Rust só com a biblioteca padrão, sem crates externas,
servidor apenas em `127.0.0.1:1950`, zero telemetria.

## A demonstração

`./bin/ara195 demo` analisa um circuito fixo de bancada e imprime
sempre os mesmos valores (referência 2026-12-16):

| Medida | Valor |
|---|---|
| Série 220 Ω + 330 Ω | **550 Ω** |
| Corrente (I = V/R, fonte de 9 V) | **16,36 mA** |
| Quedas de tensão | **3,6 V + 5,4 V** (somam os 9 V da fonte) |
| Paralelo 1 kΩ ∥ 1 kΩ | **500 Ω** |
| Divisor 10 kΩ / 10 kΩ | saída de **4,50 V** |
| LED (5 V, Vf 2 V, 20 mA) | resistor **150 Ω** (E12), dissipa 0,060 W |
| Código de cores | vermelho · vermelho · marrom · dourado = **220 Ω ±5%** |

## Como rodar

```sh
./bin/ara195 demo                       # demonstração determinística
./bin/ara195 calcular exemplo/circuito.json
./bin/ara195 cores vermelho vermelho marrom dourado
./bin/ara195 grafico assets/grafico.svg
./bin/ara195 serve                      # protoboard em http://127.0.0.1:1950
./bin/ara195 --version
```

O arquivo de circuito é JSON simples:

```json
{
  "fonte_v": 9,
  "resistores_serie_ohm": [220, 330],
  "resistores_paralelo_ohm": [1000, 1000],
  "divisor_ohm": [10000, 10000],
  "led": { "fonte_v": 5, "vf_v": 2, "corrente_ma": 20 }
}
```

Na página local, a protoboard escura com trilhas verde-placa é a
heroína: ajuste fonte, resistores e corrente do LED nos sliders e
veja corrente, divisor e resistor recalculados — com o aviso de
segurança sempre visível. Se a conta sair do esperado para bancada
iniciante (fonte alta, corrente acima de 1 A, resistor dissipando
mais de 0,25 W), o agente avisa em vez de fingir que está tudo bem.

## Gráfico

![Queda de tensão em cada componente do circuito da demonstração](assets/grafico.svg)

Gerado pelo próprio código (`./bin/ara195 grafico`), byte a byte
determinístico: o `make check` regenera e faz diff.

## API local

| Rota | O que faz |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara195","porta":1950}` |
| `GET /api/demo` | a demonstração em JSON, com avisos e segurança |
| `POST /api/calcular` | o JSON do circuito → série, corrente, quedas, divisor, LED, avisos |

## Testes

```sh
make check   # cargo test + demo + exemplo + cores + gráfico com diff
```

Os testes cobrem lei de Ohm, série/paralelo, divisor, arredondamento
E12 para cima, código de cores ida e volta, demo/gráfico
determinísticos, o JSON do circuito e o servidor de verdade
(health, demo, POST e página).

## Privacidade

Tudo roda local: o servidor escuta só em `127.0.0.1`, a página não
carrega nada de fora e nenhum dado sai da sua máquina.

## Licença

MIT — veja [LICENSE](LICENSE). Copyright (c) 2026 allyxzs.
