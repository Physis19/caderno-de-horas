export type Disciplina = { id: string; nome: string; arquivada: boolean; segundos: number };
export type Sessao = { id: string; dia: string; segundos: number };
export type Andamento = { disciplinaId: string; dia: string; acumuladoMs: number; desdeMs: number | null };

export type Estado = {
  disciplinas: Disciplina[];
  /** Disciplina na tela. */
  atual: string | null;
  /** Sessões da disciplina na tela, da mais nova para a mais antiga. */
  sessoes: Sessao[];
  andamento: Andamento | null;
  /** Tempo fora do computador, à espera de resposta. */
  ausenciaMs: number | null;
  /** Minutos sem uso até perguntar; 0 desliga. */
  limiteMin: number;
};

/** Tudo o que a tela pode pedir. Trocar onde os dados ficam é criar outra implementação disto. */
export interface Dados {
  carregar(): Promise<Estado>;
  criarDisciplina(nome: string): Promise<Estado>;
  renomearDisciplina(id: string, nome: string): Promise<Estado>;
  arquivarDisciplina(id: string, arquivada: boolean): Promise<Estado>;
  escolherDisciplina(id: string): Promise<Estado>;
  lancarSessao(disciplinaId: string, dia: string, segundos: number): Promise<[string, Estado]>;
  corrigirSessao(id: string, dia: string, segundos: number): Promise<Estado>;
  excluirSessao(id: string, excluida: boolean): Promise<Estado>;
  contar(): Promise<Estado>;
  pausar(): Promise<Estado>;
  concluir(): Promise<[string | null, Estado]>;
  /** Encerra sem contar as horas. Devolve o id para `reabrir` desfazer. */
  descartar(): Promise<[string | null, Estado]>;
  reabrir(id: string): Promise<Estado>;
  responderAusencia(descontar: boolean): Promise<Estado>;
  definirLimite(minutos: number): Promise<Estado>;
  exportar(): Promise<boolean>;
  importar(): Promise<Estado | null>;
  /** Avisa quando algo mudou fora da tela, como pelo ícone da barra. */
  aoMudar(avisar: () => void): () => void;
}
