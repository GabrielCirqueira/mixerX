# Presets e Perfis de Áudio

Permite salvar, carregar, importar, exportar e alternar instantaneamente configurações completas da cadeia de efeitos (ex.: `"Discord"`, `"Live"`, `"Noite"`).

---

## Como funciona

| Parte | Comportamento |
| :--- | :--- |
| Perfis de fábrica e do usuário | Vem com perfis base somente-leitura e permite salvar perfis personalizados no diretório local de dados do usuário |
| Troca sem estalo | Carregar um preset constrói e prepara uma nova `CadeiaPreparada` fora da thread de áudio e faz a substituição atômica via `rtrb` |
| Migração de versão | Todo arquivo JSON carrega `"versao"`. Presets antigos passam pela cadeia `migrar_v1_para_v2` antes de virar `Preset` |
| Importar / Exportar | Exporta ou importa arquivos `.json` validados pelo schema tipado, rejeitando payloads malformados ou valores fora de faixa |

## Estrutura de Dados (`Preset`)

| Campo | Tipo | Regra |
| :--- | :--- | :--- |
| `versao` | `u32` | Obrigatório; identifica a versão do schema (`VERSAO_SCHEMA_ATUAL`) |
| `id` | `PresetId` (slug validado) | Usado internamente para resolver o arquivo sem aceitar caminhos arbitrários da UI |
| `nome` | `String` (1–60 caracteres) | Nome exibido na lista, bandeja e atalhos |
| `efeitos` | Structs `Config*` tipadas | Todas com `#[serde(default)]` para retrocompatibilidade |

## Comandos Tauri

| Comando | Descrição |
| :--- | :--- |
| `listar_presets` | Retorna os presets de fábrica e os salvos pelo usuário |
| `aplicar_preset` | Carrega o preset pelo `PresetId`, prepara a cadeia e aplica no motor |
| `salvar_preset` | Valida e persiste o estado atual em disco de forma atômica (arquivo temporário + rename) |
| `remover_preset` | Remove um preset do usuário (bloqueado para presets de fábrica) |
| `exportar_preset` / `importar_preset` | Usa diálogo nativo do sistema operacional controlado pelo backend Rust |

## Testes

- `crates/mic_presets/tests/migracao.rs`: round-trip JSON sem perda; abertura de fixtures de versões anteriores (`v1`); rejeição de valores não finitos ou fora das faixas de `Decibeis`/`Hertz`; bloqueio de `PresetId` contendo `..`, `/` ou `\`.

## Código

- **Domínio e I/O:** `crates/mic_presets/src/`
- **Conversão em cadeia:** `crates/mic_motor/src/cadeia.rs`
- **Comandos:** `app/src/comandos/presets.rs`
- **Interface:** `web/src/features/presets/`
