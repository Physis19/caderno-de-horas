import { useState } from "react";
import type { Sessao } from "../dados";
import { diaPorExtenso, diasAtras, duracao, intervalo } from "../tempo";

const SEMANAS = 17;
const forca = (s: number) => (s <= 0 ? 0.09 : s < 2700 ? 0.3 : s < 4500 ? 0.5 : s < 6600 ? 0.72 : 1);

export function Quadradinhos({ sessoes }: { sessoes: Sessao[] }) {
  const [dia, setDia] = useState<string | null>(null);
  /** Quantos períodos atrás; 0 é o atual. */
  const [voltas, setVoltas] = useState(0);
  const porDia = new Map<string, number>();
  for (const s of sessoes) porDia.set(s.dia, (porDia.get(s.dia) ?? 0) + s.segundos);

  // o período atual termina hoje; os anteriores têm semanas completas
  const atual = (SEMANAS - 1) * 7 + new Date().getDay();
  const inicio = atual + voltas * SEMANAS * 7;
  const dias = Array.from({ length: voltas ? SEMANAS * 7 : atual + 1 }, (_, i) => diasAtras(inicio - i));
  const total = dias.reduce((t, d) => t + (porDia.get(d) ?? 0), 0);
  const tempo = dia ? (porDia.get(dia) ?? 0) : 0;
  const periodo = voltas ? intervalo(dias[0], dias[dias.length - 1]) : `Últimas ${SEMANAS} semanas`;
  const resumo = total ? `${periodo} · ${duracao(total)}` : voltas ? `${periodo} · sem estudo` : periodo;
  const temAntes = sessoes.some((s) => s.dia < dias[0]);

  return (
    <>
      <div key={voltas} className="dias surge" role="img" aria-label={`Estudo por dia. ${resumo}`} onPointerLeave={() => setDia(null)}>
        {dias.map((d) => (
          <i key={d} style={{ opacity: forca(porDia.get(d) ?? 0) }} onPointerEnter={() => setDia(d)} />
        ))}
      </div>
      <div className="legenda">
        <button className={temAntes ? undefined : "oculta"} onClick={() => setVoltas(voltas + 1)} aria-label="Período anterior">
          <svg viewBox="0 0 8 14" fill="none" stroke="currentColor" strokeWidth="1.6" aria-hidden="true"><path d="M7 1L1 7l6 6" /></svg>
        </button>
        <span>{dia ? `${diaPorExtenso(dia)}: ${tempo ? duracao(tempo) : "sem estudo"}` : resumo}</span>
        <button className={voltas ? undefined : "oculta"} onClick={() => setVoltas(voltas - 1)} aria-label="Próximo período">
          <svg viewBox="0 0 8 14" fill="none" stroke="currentColor" strokeWidth="1.6" aria-hidden="true"><path d="M1 1l6 6-6 6" /></svg>
        </button>
      </div>
    </>
  );
}
