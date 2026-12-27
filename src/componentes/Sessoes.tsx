import { dados, type Sessao } from "../dados";
import type { Fazer } from "../dados/useCaderno";
import { diaCurto, duracao } from "../tempo";
import { Janela } from "./Janela";

type Props = { sessoes: Sessao[]; fazer: Fazer; aoCorrigir: (s: Sessao) => void; aoFechar: () => void };

export function Sessoes({ sessoes, fazer, aoCorrigir, aoFechar }: Props) {
  return (
    <Janela titulo="Sessões" aoFechar={aoFechar}>
      <ul>
        {sessoes.map((s) => (
          <li key={s.id}>
            <span className="nome">{diaCurto(s.dia)}</span>
            <span className="tempo">{duracao(s.segundos)}</span>
            <button onClick={() => aoCorrigir(s)}>Corrigir</button>
            <button
              onClick={() =>
                fazer(() => dados.excluirSessao(s.id, true), {
                  texto: "Sessão excluída.",
                  desfazer: () => dados.excluirSessao(s.id, false),
                })
              }
            >
              Excluir
            </button>
          </li>
        ))}
      </ul>
      {!sessoes.length && <p>Nenhuma sessão registrada.</p>}
      <div className="fim"><button onClick={aoFechar}>Fechar</button></div>
    </Janela>
  );
}
