import { useEffect, useState } from "react";
import { createPortal } from "react-dom";
import { Ausencia } from "../componentes/Ausencia";
import { Disciplinas } from "../componentes/Disciplinas";
import { Lancamento } from "../componentes/Lancamento";
import { Luminaria } from "../componentes/Luminaria";
import { Quadradinhos } from "../componentes/Quadradinhos";
import { Saida, useSaindo } from "../componentes/Saida";
import { Sessoes } from "../componentes/Sessoes";
import { dados, type Andamento, type Sessao } from "../dados";
import { useCaderno } from "../dados/useCaderno";
import { useTema } from "../temas/useTema";
import { diasAtras, duracao, horasMinutos, relogio } from "../tempo";

type Aberta = { tipo: "disciplinas" | "sessoes" } | { tipo: "lancar"; sessao?: Sessao } | null;

function useSegundos(a: Andamento | null) {
  const [, redesenhar] = useState(0);
  const desde = a?.desdeMs ?? null;
  useEffect(() => {
    if (desde === null) return;
    const t = setInterval(() => redesenhar((n) => n + 1), 500);
    return () => clearInterval(t);
  }, [desde]);
  return a ? Math.max(0, Math.floor((a.acumuladoMs + (desde === null ? 0 : Date.now() - desde)) / 1000)) : 0;
}

export function Principal() {
  const { estado, aviso, setAviso, fazer } = useCaderno();
  const { tema, alternar } = useTema();
  const [aberta, setAberta] = useState<Aberta>(null);
  const segundos = useSegundos(estado?.andamento ?? null);
  const fechar = () => setAberta(null);

  if (!estado) return aviso && <p className="falha" role="alert">Não foi possível abrir seus dados: {aviso.texto}</p>;

  const { andamento, atual, sessoes } = estado;
  const disciplina = estado.disciplinas.find((d) => d.id === atual);
  const [h, min] = horasMinutos(disciplina?.segundos ?? 0);
  const domingo = diasAtras(new Date().getDay());
  const semana = sessoes.reduce((t, s) => t + (s.dia >= domingo ? s.segundos : 0), 0);
  // a luz sobe ao começar e chega ao máximo com 50 minutos
  const luz = tema === "papel" ? 0 : andamento ? Math.min(1, 0.68 + (0.32 * segundos) / 3000) : 0.5;

  const comecar = () => {
    if (!disciplina) return setAberta({ tipo: "disciplinas" });
    setAviso(null);
    void fazer(() => (andamento?.desdeMs ? dados.pausar() : dados.contar()));
  };
  const encerrar = (acao: typeof dados.concluir, texto: string) => {
    let id: string | null = null;
    void fazer(
      async () => {
        const [novo, e] = await acao();
        id = novo;
        return e;
      },
      () => (id ? { texto: `${texto}: ${duracao(segundos)}`, desfazer: () => dados.reabrir(id!) } : null),
    );
  };

  return (
    <div className={andamento ? "principal em-sessao" : "principal"}>
      <Luminaria acesa={tema === "abajur"} luz={luz} aoClicar={alternar} />
      <main>
        <h1>
          <button disabled={!!andamento} onClick={() => setAberta({ tipo: "disciplinas" })}>
            {disciplina?.nome ?? "Escolher disciplina"}
            {!andamento && <svg viewBox="0 0 14 8" fill="none" stroke="currentColor" strokeWidth="1.6" aria-hidden="true"><path d="M1 1l6 6 6-6" /></svg>}
          </button>
        </h1>
        <div key={andamento ? "relogio" : atual} className="total surge" role="timer">
          {andamento ? relogio(segundos) : <>{h}<small>h</small>{min}<small>min</small></>}
        </div>
        <p className="sub">
          {andamento ? (andamento.desdeMs ? "" : "Em pausa")
            : !disciplina ? "Crie uma disciplina para começar."
            : semana ? `${duracao(semana)} nesta semana`
            : sessoes.length ? "Nenhuma sessão nesta semana ainda" : "A primeira sessão começa aqui."}
        </p>
        <div className="linha">
          <button className="cheio grande" onClick={comecar}>{andamento ? (andamento.desdeMs ? "Pausar" : "Continuar") : "Começar a estudar"}</button>
          {andamento && <button className="surge" onClick={() => encerrar(dados.concluir, "Sessão registrada")}>Concluir sessão</button>}
          {andamento && !andamento.desdeMs && <button className="surge" onClick={() => encerrar(dados.descartar, "Sessão descartada")}>Descartar</button>}
        </div>
      </main>
      <footer>
        <Quadradinhos key={atual} sessoes={sessoes} />
        <div className="linha">
          <button disabled={!disciplina} onClick={() => setAberta({ tipo: "lancar" })}>Lançar tempo</button>
          <button disabled={!disciplina} onClick={() => setAberta({ tipo: "sessoes" })}>Ver sessões</button>
          <button onClick={async () => {
            let salvou = false;
            await fazer(async () => ((salvou = await dados.exportar()), null), () => (salvou ? { texto: "Cópia salva." } : null));
          }}>Exportar</button>
          <button onClick={() => {
            let entrou = false;
            void fazer(async () => { const e = await dados.importar(); entrou = !!e; return e; }, () => (entrou ? { texto: "Dados importados." } : null));
          }}>Importar</button>
        </div>
      </footer>

      <Saida>
        {estado.ausenciaMs !== null ? <Ausencia ms={estado.ausenciaMs} limiteMin={estado.limiteMin} fazer={fazer} />
        : aberta?.tipo === "disciplinas" ? <Disciplinas estado={estado} fazer={fazer} aoFechar={fechar} />
        : aberta?.tipo === "sessoes" ? <Sessoes sessoes={sessoes} fazer={fazer} aoFechar={fechar} aoCorrigir={(sessao) => setAberta({ tipo: "lancar", sessao })} />
        : aberta?.tipo === "lancar" && atual ? <Lancamento disciplinaId={atual} sessao={aberta.sessao} fazer={fazer} aoFechar={fechar} />
        : null}
      </Saida>
      <Saida>
        {aviso && (
          <Recado
            key={estado.ausenciaMs !== null ? "ausencia" : (aberta?.tipo ?? "tela")}
            texto={aviso.texto}
            aoDesfazer={aviso.desfazer && (() => { setAviso(null); void fazer(aviso.desfazer!); })}
            aoDispensar={() => setAviso(null)}
          />
        )}
      </Saida>
    </div>
  );
}

/** Aparece dentro do diálogo aberto, se houver: fora dele, ficaria coberto e sem clique. */
function Recado({ texto, aoDesfazer, aoDispensar }: { texto: string; aoDesfazer?: () => void; aoDispensar: () => void }) {
  const saindo = useSaindo();
  const [alvo, setAlvo] = useState<Element | null>(null);
  useEffect(() => setAlvo(document.querySelector("dialog[open]:not(.saindo)") ?? document.body), []);
  return alvo && createPortal(
    <div className={saindo ? "recado saindo" : "recado"} inert={saindo} role="status">
      <span>{texto}</span>
      {aoDesfazer && <button onClick={aoDesfazer}>Desfazer</button>}
      <button className="dispensar" onClick={aoDispensar} aria-label="Dispensar aviso">
        <svg viewBox="0 0 12 12" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" aria-hidden="true"><path d="M1 1l10 10M11 1L1 11" /></svg>
      </button>
    </div>,
    alvo,
  );
}
