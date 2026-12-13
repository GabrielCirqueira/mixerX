# Design da interface

O MixerX é **preto**: fica discreto na tela durante jogos e lives, e o verde de sinal mostra o que está ativo.

## Paleta (`web/src/theme/sistema.ts`)

| Token | Cor | Uso |
| :--- | :--- | :--- |
| `fundo` | `#000000` | Fundo da janela e da coluna lateral |
| `painel` | `#0a0a0c` | Painéis, gaveta de configurações |
| `cartao` | `#111114` | Cartões de efeito, menus, diálogos |
| `controle` / `controleRealce` | `#18181d` / `#202027` | Campos, trilhas de knob e fader |
| `borda` / `bordaForte` | `#1f1f26` / `#2c2c35` | Bordas (forte = item ativo) |
| `texto` / `textoSuave` / `textoApagado` | `#f4f4f6` / `#9b9ba8` / `#5f5f6b` | Hierarquia de texto |
| `sinal` | `#2fe08a` | Efeito ligado, arco do knob, status "Ao vivo", foco |
| `alerta` | `#f6b93b` | Redução de ganho, "alterado", avisos |
| `perigo` | `#ff4d61` | Parado, bypass ligado, apagar |

Números (valores de controles) usam fonte monoespaçada com `tabular-nums`, para não "dançar" enquanto mudam.

## Componentes de áudio (`web/src/shared/components/audio/`)

| Componente | Interação |
| :--- | :--- |
| `Knob` | Arrastar na vertical (Shift = fino), roda do mouse, setas/PageUp/PageDown/Home/End, duplo clique = padrão, clique no valor = digitar. Escala linear ou log (Hz, Q, razão, tempos). Arco bipolar a partir do 0 quando a faixa cruza o zero |
| `Fader` | Clicar/arrastar na trilha, roda, teclado, duplo clique = padrão, valor digitável |
| `Interruptor` | `role="switch"`, verde com brilho quando ligado |
| `Opcoes` | Botões segmentados (`aria-pressed`) para escolhas discretas |
| `ValorComUnidade` | Mostra `−45,0 dB`, `80 Hz`, `1,20 kHz`, `5,0 ms`, `3,0:1`; aceita `-45`, `1,2k`, `80hz` |
| `IndicadorReducao` | Barra âmbar + dB da redução de ganho, desenhada por `requestAnimationFrame` a partir do canal de telemetria (sem `setState`) |

Todos têm foco visível (`.mx-foco`: contorno verde) e rótulo acessível.

## Layout

```
┌ Marca · Preset ▾ ● ············· ● Ao vivo · [Bypass] · ⚙ ┐
├──────────────────────────────────────────────┬─────────────┤
│ Cadeia de efeitos         [Simples|Avançado] │ Medidores   │
│ 01 Ganho de entrada   02 Passa-alta  …       │ Entrada e   │
│ 06 Equalizador (largura total)               │ saída       │
└──────────────────────────────────────────────┴─────────────┘
```

Cada cartão: número na cadeia, nome, uma frase do que faz, interruptor, redução de ganho (dinâmicos) e uma faixa verde à esquerda quando ativo. O modo **Simples** mostra 1 a 3 controles principais; **Avançado**, todos.
