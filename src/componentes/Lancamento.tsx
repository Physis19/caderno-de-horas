import { useState } from "react";
import { dados, type Sessao } from "../dados";
import type { Fazer } from "../dados/useCaderno";
import { duracao, hoje } from "../tempo";
import { Janela } from "./Janela";

type Props = { disciplinaId: string; sessao?: Sessao; fazer: Fazer; aoFechar: () => void };

export function Lancamento({ disciplinaId, sessao, fazer, aoFechar }: Props) {
  const min = sessao ? Math.floor(sessao.segundos / 60) : 0;
  const [dia, setDia] = useState(sessao?.dia ?? hoje());
  const [h, setH] = useState(sessao ? String(Math.floor(min / 60)) : "");
  const [m, setM] = useState(sessao ? String(min % 60) : "");
  const [erro, setErro] = useState("");

  const salvar = async () => {
    const [hh, mm] = [Number(h), Number(m)];
    const inteiro = Number.isInteger(hh) && Number.isInteger(mm) && hh >= 0 && mm >= 0 && hh < 24 && mm < 60;
    const problema = !dia ? "Escolha o dia."
      : dia > hoje() ? "Esse dia ainda não chegou."
      : !inteiro ? "Use até 23 horas e 59 minutos."
      : hh + mm === 0 ? "Informe quanto tempo você estudou." : "";
    setErro(problema);
    if (problema) return;
    const segundos = (hh * 60 + mm) * 60;
    let ok: boolean;
    if (sessao) {
      ok = await fazer(() => dados.corrigirSessao(sessao.id, dia, segundos), {
        texto: "Sessão corrigida.",
        desfazer: () => dados.corrigirSessao(sessao.id, sessao.dia, sessao.segundos),
      });
    } else {
      let id = "";
      ok = await fazer(
        async () => {
          const [novo, estado] = await dados.lancarSessao(disciplinaId, dia, segundos);
          id = novo;
          return estado;
        },
        () => ({ texto: `Tempo lançado: ${duracao(segundos)}`, desfazer: () => dados.excluirSessao(id, true) }),
      );
    }
    if (ok) aoFechar();
  };

  return (
    <Janela titulo={sessao ? "Corrigir sessão" : "Lançar tempo"} aoFechar={aoFechar}>
      <form noValidate onSubmit={(e) => { e.preventDefault(); void salvar(); }}>
        <label>Dia<input type="date" max={hoje()} value={dia} onChange={(e) => setDia(e.target.value)} /></label>
        <div className="par">
          <label>Horas<input type="number" min={0} max={23} value={h} onChange={(e) => setH(e.target.value)} autoFocus /></label>
          <label>Minutos<input type="number" min={0} max={59} value={m} onChange={(e) => setM(e.target.value)} /></label>
        </div>
        <p className="erro" role="alert">{erro}</p>
        <div className="fim">
          <button type="button" onClick={aoFechar}>Cancelar</button>
          <button className="cheio">Salvar</button>
        </div>
      </form>
    </Janela>
  );
}
