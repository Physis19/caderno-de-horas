import { dados } from "../dados";
import type { Fazer } from "../dados/useCaderno";
import { duracao } from "../tempo";
import { Janela } from "./Janela";

type Props = { ms: number; limiteMin: number; fazer: Fazer };

export function Ausencia({ ms, limiteMin, fazer }: Props) {
  const tempo = duracao(ms / 1000);
  return (
    <Janela titulo={`Você ficou ${tempo} fora`}>
      <p>O computador ficou sem uso, mas o cronômetro continuou. Esse tempo conta como estudo?</p>
      <div className="fim">
        <button onClick={() => fazer(() => dados.responderAusencia(false))}>Eu estava estudando</button>
        <button className="cheio" onClick={() => fazer(() => dados.responderAusencia(true))}>Descontar {tempo}</button>
      </div>
      <label className="limite">
        Perguntar depois de
        <select value={limiteMin} onChange={(e) => fazer(() => dados.definirLimite(Number(e.target.value)))}>
          <option value={15}>15 minutos sem uso</option>
          <option value={30}>30 minutos sem uso</option>
          <option value={60}>1 hora sem uso</option>
          <option value={0}>só se o PC for suspenso</option>
        </select>
      </label>
    </Janela>
  );
}
