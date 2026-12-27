import { useCallback, useEffect, useState } from "react";
import { dados, type Estado } from "./index";

export type Aviso = { texto: string; desfazer?: () => Promise<Estado> };

/** Liga a tela aos dados: guarda o último estado e mostra avisos com opção de desfazer. */
export function useCaderno() {
  const [estado, setEstado] = useState<Estado | null>(null);
  const [aviso, setAviso] = useState<Aviso | null>(null);

  const fazer = useCallback(async (acao: () => Promise<Estado | null>, novo?: Aviso | (() => Aviso | null)) => {
    try {
      const e = await acao();
      if (e) setEstado(e);
      if (novo) setAviso(typeof novo === "function" ? novo() : novo);
      return true;
    } catch (erro) {
      setAviso({ texto: String(erro) });
      return false;
    }
  }, []);

  useEffect(() => {
    const recarregar = () => void fazer(() => dados.carregar());
    recarregar();
    return dados.aoMudar(recarregar);
  }, [fazer]);

  useEffect(() => {
    if (!aviso) return;
    const t = setTimeout(() => setAviso(null), 7000);
    return () => clearTimeout(t);
  }, [aviso]);

  return { estado, aviso, setAviso, fazer };
}
export type Fazer = ReturnType<typeof useCaderno>["fazer"];
