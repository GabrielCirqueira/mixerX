# Especificações de Funcionalidades e Efeitos

Cada efeito da cadeia de áudio ou recurso visível ao usuário possui um arquivo curto e objetivo nesta pasta, mantendo **sempre a mesma ordem de seções**.

---

## Modelo Obrigatório para Efeitos de Áudio

1. **Título + uma frase** definindo o que o efeito faz para o usuário.
2. **`## Como funciona`**: tabela `Parte → Comportamento` com as regras audíveis e visíveis.
3. **`## Parâmetros`**: tabela `Nome | Faixa | Padrão | Unidade | Suavizado`.
4. **`## Na cadeia`**: posição exata na cadeia, latência adicionada em amostras e orçamento estimado de CPU por bloco de 480 amostras.
5. **`## Preset (JSON)`**: recorte exato do bloco serializado em `mic_presets`.
6. **`## Comandos Tauri`**: tabela `Comando | Descrição`.
7. **`## Testes`**: caminho dos testes e invariantes verificadas.
8. **`## Código`**: localização das peças em `mic_dsp`, `mic_presets`, `mic_motor`, `app` e `web`.

---

## Catálogo Inicial

| Arquivo | Escopo |
| :--- | :--- |
| [FILTROS.md](FILTROS.md) | Passa-alta contra ronco grave e notch contra zumbido da rede (50/60 Hz) |
| [GANHO_E_LIMITER.md](GANHO_E_LIMITER.md) | Ganho de entrada e de saída e limiter de segurança com lookahead |
| [SUPRESSAO_RUIDO.md](SUPRESSAO_RUIDO.md) | Supressão neural de ruído em tempo real (DeepFilterNet3, thread dedicada) |
| [NOISE_GATE.md](NOISE_GATE.md) | Silenciamento suave abaixo do limiar de voz |
| [COMPRESSOR.md](COMPRESSOR.md) | Compressor de voz com joelho suave, detecção RMS/pico e compensação automática |
| [EQ_PARAMETRICO.md](EQ_PARAMETRICO.md) | Equalizador paramétrico de 6 bandas com gráfico de resposta |
| [DE_ESSER.md](DE_ESSER.md) | De-esser por EQ dinâmico: reduz só os agudos quando há sibilância |
| [MIXER_FONES.md](MIXER_FONES.md) | Equalizador do PC: graves, EQ de 10 bandas, 14 perfis e, no Linux, efeito por aplicativo |
| [PRESETS.md](PRESETS.md) | Salvamento, carregamento, importação/exportação e migração de versão |
| [VOZES.md](VOZES.md) | 36 vozes divertidas (tom, personagens, lugares e aparelhos) aplicadas depois do perfil |
| [INTERFACE.md](INTERFACE.md) | Páginas, Início, cabeçalho, avisos e painel Agora |
| [ATUALIZACAO.md](ATUALIZACAO.md) | Sino, aviso, instalação e proxy da atualização pelo próprio app |
| [LINUX.md](LINUX.md) | Microfone virtual, equalizador do sistema e pacotes no Linux |
