# Presets e Configuração

Salva o ajuste completo da cadeia e alterna entre perfis ("Discord", "Live", "Noite") durante a chamada, sem estalo. Nada se perde ao fechar o app.

---

## Como funciona

| Parte | Comportamento |
| :--- | :--- |
| Fábrica ("Perfis prontos" na tela) | 9 presets embutidos no executável, somente leitura: **Padrão**, **Discord e jogos**, **Headset (fone com microfone)**, **Notebook (microfone embutido)**, **Teclado barulhento**, **Microfone muito ruidoso**, **Sala silenciosa (voz natural)**, **Live e gravação** e **Voz suave**. Mexer em um deles salva sozinho uma cópia "Nome (personalizado)", que o botão "Salvar com nome" renomeia. Todos usam gate com atenuação parcial e *hold* ≥ 250 ms, para não cortar o fim das palavras |
| Usuário | Um arquivo por preset em `%APPDATA%\MixerX\presets\<uuid>.json` |
| Operações | Listar, carregar, salvar, salvar como, renomear, duplicar, apagar, importar e exportar (`.mixerx.json`) |
| Escrita atômica | Grava `<arquivo>.tmp`, força para o disco e renomeia: queda de energia nunca deixa meio arquivo |
| Salvamento automático | Cada ajuste marca o preset como "alterado"; ele vai para o disco 1 s depois do último ajuste. Alterar um preset de fábrica cria "Nome (editado)" |
| Arquivo corrompido | Fica fora da lista; carregá-lo devolve o "Padrão" e um erro claro para a interface |
| Migração | Todo arquivo tem `versao`. Sem `versao` = v1. `migrar_v1_para_v2` acrescenta id, datas e efeitos padrão. Versão mais nova que o app dá erro pedindo atualização |
| Troca sem estalo | `ControleMotor::aplicar_preset` grava os parâmetros (rampas de 20 ms) e liga ou ignora os efeitos (*crossfade* de 1 bloco). A cadeia só é remontada na 1ª vez ou se o lookahead do gate mudar |
| Valores fora da faixa | Saturados ao aplicar (um preset editado à mão ainda abre); números não finitos são recusados |

## Formato do arquivo (v2)

Campos ausentes usam o padrão, então um preset pode listar só o que muda.

```json
{
  "versao": 2,
  "id": "6f1c2a40-1b5e-4f7e-9a51-1d3c8e0b2f11",
  "nome": "Noite",
  "criado_em_ms": 1765650000000,
  "alterado_em_ms": 1765653600000,
  "bypass_geral": false,
  "efeitos": {
    "ganho_entrada": { "ganho_db": 0.0 },
    "passa_alta": { "ativo": true, "frequencia_hz": 80.0, "inclinacao_db_por_oitava": 12 },
    "notch": { "ativo": false, "rede_hz": 60, "harmonicos": true },
    "supressao_ruido": { "ativo": true, "forca_db": 30.0, "pos_filtro": false },
    "gate": { "ativo": true, "limiar_db": -45.0, "atenuacao_db": -80.0, "ataque_ms": 2.0, "hold_ms": 80.0, "release_ms": 150.0, "lookahead_ms": 2.0 },
    "eq": { "ativo": true, "bandas": [ { "ativa": true, "tipo": "prateleira_graves", "frequencia_hz": 100.0, "ganho_db": 0.0, "q": 0.707 }, "… 6 bandas" ] },
    "de_esser": { "ativo": true, "frequencia_hz": 6500.0, "limiar_db": -30.0, "reducao_maxima_db": -6.0 },
    "compressor": { "ativo": true, "limiar_db": -24.0, "razao": 3.0, "joelho_db": 6.0, "ataque_ms": 5.0, "release_ms": 120.0, "ganho_compensacao_db": 0.0, "compensacao_automatica": true, "deteccao": "rms" },
    "ganho_saida": { "ganho_db": 0.0 },
    "limiter": { "teto_db": -1.0, "release_ms": 50.0 }
  }
}
```

| Campo | Regra |
| :--- | :--- |
| `versao` | Formato do arquivo (atual: 2) |
| `id` | UUID; também é o nome do arquivo, por isso nunca aceita `..`, `/` ou `\` |
| `nome` | 1 a 60 caracteres, não só espaços |
| `efeitos` | Um bloco por efeito, na ordem da cadeia; ver o doc de cada efeito |

## Configuração do app (`configuracao.json`)

```json
{
  "versao": 1,
  "dispositivo_entrada": "id estável do microfone (tópico 3) ou null",
  "dispositivo_saida": null,
  "preset_ativo": "00000000-0000-4000-8000-000000000002",
  "interface": { "iniciar_com_windows": false, "iniciar_minimizado": false, "fechar_para_bandeja": true },
  "atalhos": { "alternar_mudo": null, "alternar_bypass": null, "proximo_preset": null }
}
```

Sem arquivo, usa o padrão. A pasta é resolvida pelo Tauri no `app` e passada a `Armazenamento::abrir`: o crate `presets` não conhece o Tauri.

## Comandos Tauri

| Comando | Descrição |
| :--- | :--- |
| `listar_presets` | Fábrica e usuário, com a origem (tópico 14) |
| `aplicar_preset` | Carrega pelo id e aplica no motor sem estalo (tópico 14) |
| `salvar_preset` / `salvar_preset_como` / `renomear_preset` / `duplicar_preset` / `apagar_preset` | Gerência (tópico 14) |
| `importar_preset` / `exportar_preset` | Com diálogo nativo controlado pelo Rust (tópico 14) |

## Testes

- `crates/presets/tests/ida_e_volta.rs`: *proptest*, qualquer preset válido vai a JSON e volta idêntico.
- `crates/presets/tests/presets.rs`:
  - os 5 de fábrica são válidos;
  - fixtures v1 e sem versão migram; versão futura e JSON cortado dão erro claro;
  - arquivo corrompido não derruba (lista sem ele, carregar volta ao "Padrão");
  - ids que não são UUID (`../`) são recusados;
  - salvar, renomear, duplicar e apagar; fábrica somente leitura;
  - escrita sem sobrar `.tmp`; exportar e importar;
  - `configuracao.json` ausente e ida e volta;
  - salvamento automático só 1 s depois do último ajuste; alterar um preset de fábrica cria "(editado)".
- `crates/motor/tests/presets_no_motor.rs`:
  - o preset grava os parâmetros e os 5 de fábrica tocam sem `NaN`;
  - **trocar de preset durante o áudio não estala** (o pior passo fica no nível do regime);
  - mudar o lookahead do gate remonta a cadeia (latência de 3,5 ms para 1,5 ms).

## Código

| Peça | Local |
| :--- | :--- |
| Modelo | `crates/presets/src/{preset.rs, configuracao.rs, erro.rs}` |
| Fábrica | `crates/presets/fabrica/*.json`, `crates/presets/src/fabrica.rs` |
| Migração | `crates/presets/src/migracao.rs`, fixtures em `crates/presets/tests/fixtures/` |
| Disco | `crates/presets/src/{armazenamento.rs, automatico.rs}` |
| Motor | `crates/motor/src/montagem.rs` (posições, conversão), `ControleMotor::aplicar_preset` |
| App / Web | tópicos 14 e 15 |
