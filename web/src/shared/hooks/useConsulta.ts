import { type QueryKey, useQuery } from '@tanstack/react-query'
import { executandoNoTauri } from '../tauri'

export function useConsulta<T>(chave: QueryKey, buscar: () => Promise<T>, fixa = false) {
  return useQuery({
    queryKey: chave,
    queryFn: buscar,
    enabled: executandoNoTauri(),
    staleTime: fixa ? Number.POSITIVE_INFINITY : 0,
  })
}
