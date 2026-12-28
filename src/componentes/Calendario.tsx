import { useEffect, useId, useRef, useState, type KeyboardEvent } from "react";
import { diaCurto, diaPorExtenso, iso, mesPorExtenso } from "../tempo";

const SEMANA = ["dom", "seg", "ter", "qua", "qui", "sex", "sáb"];
const PASSOS: Record<string, number> = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -7, ArrowDown: 7 };
const data = (dia: string) => new Date(`${dia}T12:00`);

function somarDias(dia: string, n: number) {
  const d = data(dia);
  d.setDate(d.getDate() + n);
  return iso(d);
}
/** Mesmo dia em outro mês, ou o último, se o mês for mais curto. */
function somarMeses(dia: string, n: number) {
  const d = data(dia);
  const fim = new Date(d.getFullYear(), d.getMonth() + n + 1, 0, 12);
  return iso(new Date(fim.getFullYear(), fim.getMonth(), Math.min(d.getDate(), fim.getDate()), 12));
}

type Props = { rotulo: string; valor: string; max: string; aoMudar: (dia: string) => void };

/** Escolha do dia. O calendário nativo é desenhado pelo sistema e não segue o tema do app. */
export function Calendario({ rotulo, valor, max, aoMudar }: Props) {
  const id = useId();
  const botao = useRef<HTMLButtonElement>(null);
  const grade = useRef<HTMLDivElement>(null);
  const [aberto, setAberto] = useState(false);
  const [foco, setFoco] = useState(valor);
  const focar = useRef(false);

  useEffect(() => {
    if (!focar.current) return;
    focar.current = false;
    grade.current?.querySelector<HTMLElement>("[tabindex='0']")?.focus();
  }, [aberto, foco]);

  const ir = (dia: string, comFoco = false) => {
    focar.current = comFoco;
    setFoco(dia > max ? max : dia);
  };
  const fechar = () => {
    setAberto(false);
    botao.current?.focus();
  };
  const teclar = (e: KeyboardEvent) => {
    if (e.key === "Escape") {
      // fecha só o calendário, não o diálogo
      e.preventDefault();
      e.stopPropagation();
      fechar();
    }
  };
  const andar = (e: KeyboardEvent) => {
    const novo = e.key in PASSOS ? somarDias(foco, PASSOS[e.key])
      : e.key === "PageUp" ? somarMeses(foco, -1)
      : e.key === "PageDown" ? somarMeses(foco, 1) : null;
    if (!novo) return;
    e.preventDefault();
    if (novo <= max || foco !== max) ir(novo, true);
  };

  const mes = foco.slice(0, 7);
  const primeiro = data(`${mes}-01`);
  const total = new Date(primeiro.getFullYear(), primeiro.getMonth() + 1, 0).getDate();

  return (
    <div className="campo">
      <span id={id}>{rotulo}</span>
      <button
        ref={botao}
        id={`${id}-dia`}
        type="button"
        className="escolha"
        aria-expanded={aberto}
        aria-labelledby={`${id} ${id}-dia`}
        onClick={() => {
          ir(valor, !aberto);
          setAberto(!aberto);
        }}
      >
        {diaCurto(valor)}
        <svg viewBox="0 0 14 8" fill="none" stroke="currentColor" strokeWidth="1.6" aria-hidden="true"><path d="M1 1l6 6 6-6" /></svg>
      </button>
      {aberto && (
        <div className="calendario" role="group" aria-label="Calendário" onKeyDown={teclar}>
          <div className="mes">
            <button type="button" aria-label="Mês anterior" onClick={() => ir(somarMeses(foco, -1))}>
              <svg viewBox="0 0 8 14" fill="none" stroke="currentColor" strokeWidth="1.6" aria-hidden="true"><path d="M7 1L1 7l6 6" /></svg>
            </button>
            <span aria-live="polite">{mesPorExtenso(foco)}</span>
            <button type="button" aria-label="Próximo mês" disabled={mes >= max.slice(0, 7)} onClick={() => ir(somarMeses(foco, 1))}>
              <svg viewBox="0 0 8 14" fill="none" stroke="currentColor" strokeWidth="1.6" aria-hidden="true"><path d="M1 1l6 6-6 6" /></svg>
            </button>
          </div>
          <div className="semana" aria-hidden="true">{SEMANA.map((s) => <span key={s}>{s}</span>)}</div>
          <div key={mes} ref={grade} className="grade" onKeyDown={andar}>
            {Array.from({ length: total }, (_, i) => {
              const dia = `${mes}-${String(i + 1).padStart(2, "0")}`;
              return (
                <button
                  key={dia}
                  type="button"
                  style={i ? undefined : { gridColumnStart: primeiro.getDay() + 1 }}
                  className={dia === valor ? "cheio" : dia === max ? "atual" : undefined}
                  disabled={dia > max}
                  tabIndex={dia === foco ? 0 : -1}
                  aria-label={diaPorExtenso(dia)}
                  aria-pressed={dia === valor}
                  onClick={() => {
                    aoMudar(dia);
                    fechar();
                  }}
                >
                  {i + 1}
                </button>
              );
            })}
          </div>
        </div>
      )}
    </div>
  );
}
