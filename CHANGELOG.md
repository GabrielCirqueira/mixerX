# Changelog

Formato: [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/). Versão única do workspace, [SemVer](https://semver.org/lang/pt-BR/).

## [1.0.0] — 2026-12-13

Primeira versão completa (tópicos 1 a 20 do roadmap).

### Áudio
- Microfone → cadeia de efeitos → VB-Cable, a 48 kHz em blocos de 10 ms, com reamostragem e correção de deriva entre os relógios dos dispositivos.
- Cadeia: ganho de entrada, passa-alta, anti-zumbido (50/60 Hz), supressão de ruído por IA (DeepFilterNet3), noise gate, equalizador de 6 bandas, de-esser, compressor, ganho de saída e limiter de segurança.
- Troca de preset, liga/desliga de efeitos, bypass e mudo sem estalo (rampas e *crossfade*); latência constante.
- Monitor nos fones (tratado ou original) e teste A/B de 10 s com exportação em WAV.
- Reconexão automática (microfone USB, Bluetooth, hibernação) com espera crescente.

### Interface
- Tela preta com a cadeia em cartões, modo simples/avançado, knobs e faders com unidade, digitação e duplo clique para o padrão.
- Medidores de entrada/saída e redução de ganho, espectro da saída e curva do EQ com pontos arrastáveis.
- Presets: 5 de fábrica, salvar, salvar como, renomear, duplicar, apagar, importar e exportar; salvamento automático.
- Primeiro uso guiado (VB-Cable, microfone, preset, teste A/B e Discord).

### Windows
- Bandeja com estado, menu e troca de preset; fechar esconde na bandeja; instância única.
- Atalhos globais (mutar, segurar para falar, bypass, próximo/anterior preset) e aviso "MUTADO" sobre jogos.
- Iniciar com o Windows, minimizado.
- Instalador NSIS por usuário, em português, com o modelo de IA embutido no executável.
