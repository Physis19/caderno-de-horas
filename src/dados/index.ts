import { isTauri } from "@tauri-apps/api/core";
import { dadosNavegador } from "./navegador";
import { dadosTauri } from "./tauri";
import type { Dados } from "./tipos";

export * from "./tipos";
export const dados: Dados = isTauri() ? dadosTauri : dadosNavegador;
