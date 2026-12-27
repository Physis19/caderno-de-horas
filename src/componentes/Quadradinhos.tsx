import { useState } from "react";
import type { Sessao } from "../dados";
import { diaPorExtenso, diasAtras, duracao } from "../tempo";

const SEMANAS = 17;
const forca = (s: number) => (s <= 0 ? 0.09 : s < 2700 ? 0.3 : s < 4500 ? 0.5 : s < 6600 ? 0.72 : 1);

export function Quadradinhos({ sessoes }: { sessoes: Sessao[] }) {
  const [dia, setDia] = useState<string | null>(null);
  const porDia = new Map<string, number>();
  for (const s of sessoes) porDia.set(s.dia, (porDia.get(s.dia) ?? 0) + s.segundos);
  const inicio = (SEMANAS - 1) * 7 + new Date().getDay();
  const dias = Array.from({ length: inicio + 1 }, (_, i) => diasAtras(inicio - i));
  const tempo = dia ? (porDia.get(dia) ?? 0) : 0;
  return (
    <>
      <div className="dias" role="img" aria-label={`Estudo por dia nas últimas ${SEMANAS} semanas`} onPointerLeave={() => setDia(null)}>
        {dias.map((d) => (
          <i key={d} style={{ opacity: forca(porDia.get(d) ?? 0) }} onPointerEnter={() => setDia(d)} />
        ))}
      </div>
      <p className="legenda">{dia ? `${diaPorExtenso(dia)}: ${tempo ? duracao(tempo) : "sem estudo"}` : `Últimas ${SEMANAS} semanas`}</p>
    </>
  );
}
