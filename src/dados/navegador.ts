import { hoje } from "../tempo";
import type { Andamento, Dados, Estado } from "./tipos";

/** Versão de desenvolvimento, para `npm run dev`: guarda no navegador, sem barra nem inatividade. */
type Guardado = {
  disciplinas: { id: string; nome: string; arquivada: boolean }[];
  sessoes: { id: string; disciplinaId: string; dia: string; segundos: number; excluida: boolean }[];
  atual: string | null;
  andamento: Andamento | null;
  ausenciaMs: number | null;
  limiteMin: number;
};
const CHAVE = "caderno-dev";
const ler = (): Guardado =>
  JSON.parse(localStorage.getItem(CHAVE) ?? "null") ?? {
    disciplinas: [], sessoes: [], atual: null, andamento: null, ausenciaMs: null, limiteMin: 15,
  };

function estado(g: Guardado): Estado {
  const vivas = g.sessoes.filter((s) => !s.excluida);
  const ativas = g.disciplinas.filter((d) => !d.arquivada);
  const atual = g.andamento?.disciplinaId ?? (ativas.find((d) => d.id === g.atual) ?? ativas[0])?.id ?? null;
  return {
    atual,
    disciplinas: g.disciplinas.map((d) => ({
      ...d,
      segundos: vivas.reduce((t, s) => t + (s.disciplinaId === d.id ? s.segundos : 0), 0),
    })),
    sessoes: vivas.filter((s) => s.disciplinaId === atual).sort((a, b) => b.dia.localeCompare(a.dia)),
    andamento: g.andamento,
    ausenciaMs: g.ausenciaMs,
    limiteMin: g.limiteMin,
  };
}
async function mudar<T>(f: (g: Guardado) => T): Promise<[T, Estado]> {
  const g = ler();
  const r = f(g);
  localStorage.setItem(CHAVE, JSON.stringify(g));
  return [r, estado(g)];
}
const so = async (f: (g: Guardado) => void) => (await mudar(f))[1];
const total = (a: Andamento) => a.acumuladoMs + (a.desdeMs ? Date.now() - a.desdeMs : 0);
const naoTem = async () => {
  throw "Disponível só no app instalado.";
};

const encerrar = (excluida: boolean) =>
  mudar((g) => {
    const a = g.andamento;
    g.andamento = null;
    const segundos = a ? Math.floor(total(a) / 1000) : 0;
    if (!a || segundos < 1) return null;
    const id = crypto.randomUUID();
    g.sessoes.push({ id, disciplinaId: a.disciplinaId, dia: a.dia, segundos, excluida });
    return id;
  });

export const dadosNavegador: Dados = {
  carregar: async () => estado(ler()),
  criarDisciplina: (nome) =>
    so((g) => {
      g.atual = crypto.randomUUID();
      g.disciplinas.push({ id: g.atual, nome: nome.trim(), arquivada: false });
    }),
  renomearDisciplina: (id, nome) => so((g) => void (g.disciplinas.find((d) => d.id === id)!.nome = nome.trim())),
  arquivarDisciplina: (id, arquivada) =>
    so((g) => {
      g.disciplinas.find((d) => d.id === id)!.arquivada = arquivada;
      if (!arquivada) g.atual = id;
    }),
  escolherDisciplina: (id) => so((g) => void (g.atual = id)),
  lancarSessao: (disciplinaId, dia, segundos) =>
    mudar((g) => {
      const id = crypto.randomUUID();
      g.sessoes.push({ id, disciplinaId, dia, segundos, excluida: false });
      return id;
    }),
  corrigirSessao: (id, dia, segundos) => so((g) => void Object.assign(g.sessoes.find((s) => s.id === id)!, { dia, segundos })),
  excluirSessao: (id, excluida) => so((g) => void (g.sessoes.find((s) => s.id === id)!.excluida = excluida)),
  contar: () =>
    so((g) => {
      g.andamento ??= { disciplinaId: estado(g).atual!, dia: hoje(), acumuladoMs: 0, desdeMs: null };
      g.andamento.desdeMs ??= Date.now();
    }),
  pausar: () => so((g) => void (g.andamento &&= { ...g.andamento, acumuladoMs: total(g.andamento), desdeMs: null })),
  concluir: () => encerrar(false),
  descartar: () => encerrar(true),
  reabrir: (id) =>
    so((g) => {
      const s = g.sessoes.find((x) => x.id === id)!;
      s.excluida = true;
      g.andamento = { disciplinaId: s.disciplinaId, dia: s.dia, acumuladoMs: s.segundos * 1000, desdeMs: null };
    }),
  responderAusencia: (descontar) =>
    so((g) => {
      if (descontar && g.andamento) g.andamento.acumuladoMs -= Math.min(g.ausenciaMs ?? 0, total(g.andamento));
      g.ausenciaMs = null;
    }),
  definirLimite: (minutos) => so((g) => void (g.limiteMin = minutos)),
  exportar: naoTem,
  importar: naoTem,
  aoMudar: () => () => {},
};
