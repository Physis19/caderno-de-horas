const dois = (n: number) => String(n).padStart(2, "0");
export const iso = (d: Date) => `${d.getFullYear()}-${dois(d.getMonth() + 1)}-${dois(d.getDate())}`;
export const hoje = () => iso(new Date());
export function diasAtras(n: number) {
  const d = new Date();
  d.setHours(12, 0, 0, 0);
  d.setDate(d.getDate() - n);
  return iso(d);
}
export function duracao(segundos: number) {
  const m = Math.floor(segundos / 60);
  if (segundos > 0 && m < 1) return "menos de 1min";
  return m >= 60 ? `${Math.floor(m / 60)}h ${dois(m % 60)}min` : `${m}min`;
}
export function relogio(segundos: number) {
  const h = Math.floor(segundos / 3600);
  return `${h ? `${h}:` : ""}${dois(Math.floor(segundos / 60) % 60)}:${dois(segundos % 60)}`;
}
export const horasMinutos = (segundos: number) => {
  const m = Math.floor(segundos / 60);
  return [String(Math.floor(m / 60)), dois(m % 60)] as const;
};
export const diaPorExtenso = (dia: string) =>
  new Date(`${dia}T12:00`).toLocaleDateString("pt-BR", { weekday: "long", day: "numeric", month: "long" });
export const mesPorExtenso = (dia: string) =>
  new Date(`${dia}T12:00`).toLocaleDateString("pt-BR", { month: "long", year: "numeric" });
/** Meses de um período: "abr. a ago. de 2026". */
export function intervalo(de: string, ate: string) {
  const mes = (dia: string) => new Date(`${dia}T12:00`).toLocaleDateString("pt-BR", { month: "short" });
  const [anoDe, anoAte] = [de.slice(0, 4), ate.slice(0, 4)];
  return `${mes(de)}${anoDe === anoAte ? "" : ` de ${anoDe}`} a ${mes(ate)} de ${anoAte}`;
}
export const diaCurto = (dia: string) =>
  new Date(`${dia}T12:00`).toLocaleDateString("pt-BR", { day: "numeric", month: "short", year: "numeric" });
