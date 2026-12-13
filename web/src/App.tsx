import { CheckCircle2, Mic } from 'lucide-react'
import { useEffect, useState } from 'react'
import { type StatusAmbiente, obterStatusAmbiente } from './api/tauri'

const CAMADAS_ARQUITETURA = [
  { modulo: 'crates/dsp', papel: 'Trait Processador e módulos base (sem I/O)' },
  { modulo: 'crates/motor', papel: 'Cadeia, parâmetros atômicos, fila rtrb e telemetria' },
  { modulo: 'crates/dispositivos', papel: 'Infraestrutura cpal / WASAPI / VB-Cable' },
  { modulo: 'crates/presets', papel: 'Modelos serializáveis (serde)' },
  { modulo: 'app + web', papel: 'Shell Tauri 2 + interface React 19 / TypeScript' },
] as const

export function App() {
  const [status, setStatus] = useState<StatusAmbiente | null>(null)
  const [erro, setErro] = useState<string | null>(null)

  useEffect(() => {
    let ativo = true

    obterStatusAmbiente()
      .then((dados) => {
        if (ativo) {
          setStatus(dados)
        }
      })
      .catch(() => {
        if (ativo) {
          setErro('Não foi possível consultar o estado inicial do backend Tauri.')
        }
      })

    return () => {
      ativo = false
    }
  }, [])

  return (
    <main className="container">
      <header className="header">
        <div className="brand">
          <span className="brand-icon" aria-hidden="true">
            <Mic size={20} />
          </span>
          <div>
            <h1>{status?.nomeApp ?? 'MixerX'}</h1>
            <p>Setup inicial concluído — pronto para implementação da cadeia de áudio</p>
          </div>
        </div>
        <span className="badge">
          <CheckCircle2 size={14} />
          Ambiente pronto
        </span>
      </header>

      <section className="card" aria-label="Diagnóstico do ambiente">
        <h2>Diagnóstico Inicial</h2>
        {erro ? (
          <p>{erro}</p>
        ) : (
          <div className="grid">
            <div className="stat">
              <span className="stat-label">Versão</span>
              <span className="stat-value">{status?.versao ?? 'Carregando...'}</span>
            </div>
            <div className="stat">
              <span className="stat-label">Backend de Áudio</span>
              <span className="stat-value">{status?.backendAudio ?? 'Carregando...'}</span>
            </div>
            <div className="stat">
              <span className="stat-label">Preset Inicial</span>
              <span className="stat-value">{status?.presetAtivo ?? 'Carregando...'}</span>
            </div>
            <div className="stat">
              <span className="stat-label">Bypass Geral</span>
              <span className="stat-value">{status?.bypassAtivo ? 'Ativo' : 'Inativo'}</span>
            </div>
          </div>
        )}
      </section>

      <section className="card" aria-label="Camadas configuradas">
        <h2>Estrutura do Workspace</h2>
        <ul className="layers">
          {CAMADAS_ARQUITETURA.map((item) => (
            <li key={item.modulo}>
              <code>{item.modulo}</code>
              <span>{item.papel}</span>
            </li>
          ))}
        </ul>
      </section>
    </main>
  )
}
