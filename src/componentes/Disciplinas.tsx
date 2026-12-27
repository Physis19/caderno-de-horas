import { useState } from "react";
import { dados, type Disciplina, type Estado } from "../dados";
import type { Fazer } from "../dados/useCaderno";
import { duracao } from "../tempo";
import { Janela } from "./Janela";

type Props = { estado: Estado; fazer: Fazer; aoFechar: () => void };

export function Disciplinas({ estado, fazer, aoFechar }: Props) {
  const [nome, setNome] = useState("");
  const [editando, setEditando] = useState<string | null>(null);
  const ativas = estado.disciplinas.filter((d) => !d.arquivada);
  const arquivadas = estado.disciplinas.filter((d) => d.arquivada);

  const arquivar = (d: Disciplina) =>
    fazer(() => dados.arquivarDisciplina(d.id, !d.arquivada), {
      texto: d.arquivada ? "Disciplina reaberta." : "Disciplina arquivada. As horas continuam guardadas.",
      desfazer: () => dados.arquivarDisciplina(d.id, d.arquivada),
    });
  const salvar = async () => {
    const ok = await fazer(() => (editando ? dados.renomearDisciplina(editando, nome) : dados.criarDisciplina(nome)));
    if (!ok) return;
    setNome("");
    if (editando) setEditando(null);
    else aoFechar();
  };

  return (
    <Janela titulo="Disciplinas" aoFechar={aoFechar}>
      <ul>
        {ativas.map((d) => (
          <li key={d.id}>
            <button className={d.id === estado.atual ? "nome atual" : "nome"} onClick={async () => (await fazer(() => dados.escolherDisciplina(d.id))) && aoFechar()}>
              {d.nome}
            </button>
            <span className="tempo">{duracao(d.segundos)}</span>
            <button onClick={() => { setEditando(d.id); setNome(d.nome); }}>Renomear</button>
            <button onClick={() => arquivar(d)}>Arquivar</button>
          </li>
        ))}
      </ul>
      {arquivadas.length > 0 && <h3>Arquivadas</h3>}
      <ul>
        {arquivadas.map((d) => (
          <li key={d.id}>
            <span className="nome">{d.nome}</span>
            <span className="tempo">{duracao(d.segundos)}</span>
            <button onClick={() => arquivar(d)}>Reabrir</button>
          </li>
        ))}
      </ul>
      <form onSubmit={(e) => { e.preventDefault(); void salvar(); }}>
        <label>
          {editando ? "Novo nome" : "Nova disciplina"}
          <input value={nome} onChange={(e) => setNome(e.target.value)} maxLength={60} required autoFocus />
        </label>
        <div className="fim">
          <button type="button" onClick={editando ? () => { setEditando(null); setNome(""); } : aoFechar}>{editando ? "Cancelar" : "Fechar"}</button>
          <button className="cheio">{editando ? "Salvar nome" : "Adicionar"}</button>
        </div>
      </form>
    </Janela>
  );
}
