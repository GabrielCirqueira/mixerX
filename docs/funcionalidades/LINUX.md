# Linux

No Linux (PulseAudio ou PipeWire via `pactl`) o MixerX não usa VB-Cable. Ele cria os aparelhos virtuais sozinho.

## Aparelhos

| Nome no sistema | Nome na tela | Para quê |
| :--- | :--- | :--- |
| `mixerx_saida` | MixerX (saída para o Discord) | O MixerX escreve a voz tratada aqui |
| `mixerx_microfone` | MixerX Microfone | O que o Discord escolhe como microfone (é o monitor da saída acima) |
| `mixerx_audio` | MixerX Áudio (som do sistema) | Por onde passa o som do PC quando o equalizador está ligado. Nunca é usado como cabo do microfone |

No Discord: **Configurações → Voz e vídeo → Dispositivo de entrada: MixerX Microfone**. Desligue a supressão de ruído e o ganho automático do Discord.

## Equalizador do PC

Ao ligar, a saída padrão vira `mixerx_audio` e os programas que já estão tocando são movidos para lá, menos os fluxos do próprio MixerX. Ao desligar ou fechar, a saída anterior volta.

Cada aplicativo pode ficar de fora do equalizador. A lista só existe no Linux. Ver [MIXER_FONES.md](MIXER_FONES.md).

## O que não é um problema

Com o equalizador ligado, a saída padrão do sistema **é** “MixerX Áudio (som do sistema)”. O som continua nos fones. O aviso vermelho do topo só aparece se a saída padrão for “MixerX (saída para o Discord)”.

## Dados e pacotes

| Item | Onde |
| :--- | :--- |
| Configuração e perfis | `~/.local/share/com.cirqueirax.mixerx/` (`configuracao.json`, `presets/`) |
| Pacote Debian/Ubuntu/Mint | `MixerX_X.Y.Z_amd64.deb`, nome do pacote `mixer-x`, executável `/usr/bin/mixerx` |
| AppImage | `MixerX_X.Y.Z_amd64.AppImage` |
| Atualizar pelo app | O `.deb` pede senha com `pkexec`. O AppImage se substitui. Ver [ATUALIZACAO.md](ATUALIZACAO.md) |

## Código

`crates/dispositivos/src/cabo_linux.rs`, `crates/dispositivos/src/nativo.rs` (host PulseAudio compartilhado; portas sem plugue ficam fora da lista).
