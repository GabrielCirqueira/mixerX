# Vozes divertidas

Transforma a voz **depois** do perfil: o ruído, o volume e o timbre continuam tratados, e a voz escolhida vai para o Discord e para o monitor. Vale para todos os perfis (fica em `configuracao.json`, campo `voz`).

## As 16 vozes

| Grupo | Vozes | Peças usadas |
| :--- | :--- | :--- |
| Mudar o tom | Esquilo, Criança, Grave, Gigante | Mudança de tom (linha de atraso), prateleiras |
| Personagens | Robô, Alienígena, Demônio, Fantasma, Monstro | Modulação em anel, vibrato, tremolo, distorção, eco curto metálico, reverb |
| Lugares | Caverna, Estádio, Banheiro, Debaixo d'água | Eco com realimentação, reverb Freeverb, passa-baixa |
| Aparelhos | Rádio antigo, Telefone, Megafone | Passa-faixa, distorção, *bitcrusher* |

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
