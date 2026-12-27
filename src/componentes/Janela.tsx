import { useEffect, useRef, type ReactNode } from "react";

type Props = { titulo: string; aoFechar?: () => void; children: ReactNode };

/** Diálogo sobre a tela. Sem `aoFechar`, a pessoa precisa escolher uma resposta. */
export function Janela({ titulo, aoFechar, children }: Props) {
  const ref = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    const d = ref.current!;
    if (!d.open) d.showModal();
    return () => d.close();
  }, []);
  return (
    <dialog
      ref={ref}
      aria-label={titulo}
      onCancel={(e) => {
        e.preventDefault();
        aoFechar?.();
      }}
      onKeyDown={(e) => e.key === "Escape" && !aoFechar && e.preventDefault()}
    >
      <h2>{titulo}</h2>
      {children}
    </dialog>
  );
}
