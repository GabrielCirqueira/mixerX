# Vozes divertidas

Transforma a voz **depois** do perfil: o ruído, o volume e o timbre continuam tratados, e a voz escolhida vai para o Discord e para o monitor. Vale para todos os perfis (fica em `configuracao.json`, campo `voz`).

## As 36 vozes

| Grupo | Vozes | Peças usadas |
| :--- | :--- | :--- |
| Mudar o tom | Homem, Mulher, Esquilo, Criança, Grave, Gigante, Voz aguda, Locutor | Mudança de tom (linha de atraso), prateleiras |
| Personagens | Robô, Alienígena, Demônio, Fantasma, Monstro, Zumbi, Velhinho, Ciborgue, Vilão mascarado, Anjo, Inseto, Com frio, Tonto | Modulação em anel, vibrato, tremolo, distorção, eco curto metálico, reverb |
| Lugares | Caverna, Estádio, Banheiro, Debaixo d'água, Catedral, Eco de montanha, Dentro do tubo, Aviso de aeroporto | Eco com realimentação, reverb Freeverb, ressonância (sino estreito + eco de 3 ms), passa-baixa |
| Aparelhos | Rádio antigo, Telefone, Megafone, Walkie-talkie, Drive-thru, Videogame 8 bits, Disco antigo | Passa-faixa, distorção, *bitcrusher*, vibrato lento (*wow* do vinil) |

As 18 vozes acrescentadas na 1.2.0 e Homem/Mulher (1.2.5) ficam no fim de `TipoVoz::TODAS`: o código numérico das anteriores não muda (teste `as_vozes_antigas_mantem_o_codigo`). Homem é o código 35 e Mulher o 36.

| Voz | O que faz |
| :--- | :--- |
| Homem | −4 semitons, reforço estreito em 160 Hz, corta acima de 4 kHz e tira 3 dB em 6 kHz |
| Mulher | +5 semitons, corta abaixo de 130 Hz, reforço em 2,8 kHz e +2 dB em 5,5 kHz |

## Como funciona

- `dsp::voz`: `MudancaTom` (duas cabeças em contrafase com janela sen², ~33 ms), `Eco`, `Vibrato`, `Reverb` (8 pentes + 4 passa-tudo) e `ProcessadorVoz`, que aplica a `Receita` de cada `TipoVoz`. Tudo é alocado na criação; o bloco não aloca.
- **Intensidade** (0–100 %): leva da voz natural até a receita completa (semitons, misturas e ganho escalam juntos; suavizada em ~30 ms).
- **Troca de voz**: o som atual some em um bloco (10 ms) e o novo entra no seguinte, sem estalo. `Nenhuma` não custa nada.
- **Segurança**: saturação suave acima de 0,8, então a saída nunca passa de 1,0.
- **Bypass geral** desliga a voz junto com os efeitos.
- No motor (`motor::voz`), o `EfeitoVoz` roda logo depois da cadeia e antes do monitor, da gravação A/B e da saída. `ParametrosVoz` (atômicos) sobrevive à troca de dispositivo.

## Limitações

- As vozes de tom somam ~16–33 ms de atraso (meia janela, em média).
- Masculino ↔ feminino com DSP clássico soa artificial; vozes realistas precisariam de conversão por IA.
- Não há vozes de pessoas reais.
