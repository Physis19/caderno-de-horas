import { createContext, useContext, useEffect, useRef, useState, type ReactNode } from "react";

const Saindo = createContext(false);
/** Dentro de `Saida`: `true` enquanto a peça se despede. */
export const useSaindo = () => useContext(Saindo);

/** Igual à duração de `.saindo`, no CSS. */
const SAIDA_MS = 180;

/** Quando o conteúdo some, mantém o último na tela até a animação de saída terminar. */
export function Saida({ children }: { children: ReactNode }) {
  const presente = !!children;
  const ultimo = useRef<ReactNode>(null);
  const [, redesenhar] = useState(0);
  useEffect(() => {
    if (presente) ultimo.current = children;
  });
  useEffect(() => {
    if (presente) return;
    const t = setTimeout(() => {
      ultimo.current = null;
      redesenhar((n) => n + 1);
    }, SAIDA_MS);
    return () => clearTimeout(t);
  }, [presente]);
  return <Saindo value={!presente}>{presente ? children : ultimo.current}</Saindo>;
}
