import { useEffect, useState } from "react";

export type Tema = "papel" | "abajur";
const CHAVE = "tema";

export function useTema() {
  const [tema, setTema] = useState<Tema>(() =>
    localStorage.getItem(CHAVE) === "abajur" ? "abajur" : "papel",
  );
  useEffect(() => {
    document.documentElement.dataset.tema = tema;
    localStorage.setItem(CHAVE, tema);
  }, [tema]);
  const alternar = () => setTema((t) => (t === "papel" ? "abajur" : "papel"));
  return { tema, alternar };
}
