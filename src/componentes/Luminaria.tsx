type Props = { acesa: boolean; luz: number; aoClicar: () => void };

export function Luminaria({ acesa, luz, aoClicar }: Props) {
  return (
    <>
      <div className="halo" style={{ opacity: luz }} />
      <div className="luz" style={{ opacity: luz }} />
      <button className="luminaria" onClick={aoClicar} aria-label={acesa ? "Apagar o abajur" : "Acender o abajur"}>
        <svg key={String(acesa)} viewBox="0 0 170 158" fill="none" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
          <path d="M85 0v42" stroke="var(--tinta)" strokeWidth="2" />
          <g className="cordinha">
            <path d="M112 108v34" stroke="var(--tinta)" strokeWidth="1.5" />
            <circle cx="112" cy="146" r="4" fill="var(--tinta)" />
          </g>
          <path d="M69 110a16 16 0 0 0 32 0z" fill="var(--lampada)" stroke="var(--tinta)" strokeWidth="2" />
          <path d="M76 42h18v11c24 5 43 25 48 57H28c5-32 24-52 48-57z" fill="var(--cupula)" />
        </svg>
      </button>
    </>
  );
}
