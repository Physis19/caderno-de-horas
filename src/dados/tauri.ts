import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Dados } from "./tipos";

/** App de verdade: tudo passa pelo Rust, que grava em SQLite. */
export const dadosTauri: Dados = {
  carregar: () => invoke("carregar"),
  criarDisciplina: (nome) => invoke("criar_disciplina", { nome }),
  renomearDisciplina: (id, nome) => invoke("renomear_disciplina", { id, nome }),
  arquivarDisciplina: (id, arquivada) => invoke("arquivar_disciplina", { id, arquivada }),
  escolherDisciplina: (id) => invoke("escolher_disciplina", { id }),
  lancarSessao: (disciplinaId, dia, segundos) => invoke("lancar_sessao", { disciplinaId, dia, segundos }),
  corrigirSessao: (id, dia, segundos) => invoke("corrigir_sessao", { id, dia, segundos }),
  excluirSessao: (id, excluida) => invoke("excluir_sessao", { id, excluida }),
  contar: () => invoke("contar"),
  pausar: () => invoke("pausar"),
  concluir: () => invoke("concluir"),
  descartar: () => invoke("descartar"),
  reabrir: (id) => invoke("reabrir", { id }),
  responderAusencia: (descontar) => invoke("responder_ausencia", { descontar }),
  definirLimite: (minutos) => invoke("definir_limite", { minutos }),
  exportar: () => invoke("exportar"),
  importar: () => invoke("importar"),
  aoMudar(avisar) {
    const parar = listen("mudou", avisar);
    return () => void parar.then((f) => f());
  },
};
