// Junta os avisos de licença das bibliotecas que vão dentro do app.
// Uso: node ferramentas/licencas.mjs
import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

const DESTINO = "LICENCAS-DE-TERCEIROS.txt";
const ALVOS = ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"];
const AVISO = /^(licen[sc]e|copying|copyright|notice|unlicense)/i;

function avisos(pasta) {
  return readdirSync(pasta, { withFileTypes: true })
    .filter((a) => a.isFile() && AVISO.test(a.name) && !/\.(rs|js|json|html)$/i.test(a.name))
    .map((a) => a.name)
    .sort()
    .map((nome) =>
      readFileSync(join(pasta, nome), "utf8").replace(/\r\n?/g, "\n").replace(/[ \t]+$/gm, "").trim(),
    )
    .filter(Boolean);
}

const pacotes = new Map();

// Rust: segue as dependências normais, sem as de teste e de compilação.
for (const alvo of ALVOS) {
  const dados = JSON.parse(
    execFileSync(
      "cargo",
      ["metadata", "--locked", "--format-version", "1", "--filter-platform", alvo, "--manifest-path", "src-tauri/Cargo.toml"],
      { maxBuffer: 1 << 28, stdio: ["ignore", "pipe", "inherit"] },
    ),
  );
  const nos = new Map(dados.resolve.nodes.map((n) => [n.id, n]));
  const porId = new Map(dados.packages.map((p) => [p.id, p]));
  const vistos = new Set();
  const fila = [dados.resolve.root];
  while (fila.length) {
    const id = fila.pop();
    if (vistos.has(id)) continue;
    vistos.add(id);
    for (const d of nos.get(id).deps) if (d.dep_kinds.some((k) => k.kind === null)) fila.push(d.pkg);
  }
  vistos.delete(dados.resolve.root);
  for (const id of vistos) {
    const p = porId.get(id);
    pacotes.set(`${p.name} ${p.version}`, {
      licenca: p.license ?? "ver o texto",
      autores: p.authors,
      fonte: `https://crates.io/crates/${p.name}/${p.version}`,
      textos: avisos(dirname(p.manifest_path)),
    });
  }
}

// npm: só o que vai para a interface.
const trava = JSON.parse(readFileSync("package-lock.json", "utf8"));
for (const [pasta, p] of Object.entries(trava.packages)) {
  if (!pasta || p.dev || !existsSync(pasta)) continue;
  const nome = pasta.split("node_modules/").pop();
  pacotes.set(`${nome} ${p.version}`, {
    licenca: p.license ?? "ver o texto",
    autores: [],
    fonte: `https://www.npmjs.com/package/${nome}/v/${p.version}`,
    textos: avisos(pasta),
  });
}

// Partes que não aparecem nas listas do Cargo e do npm.
pacotes.set("Biblioteca padrão do Rust", {
  licenca: "MIT OR Apache-2.0",
  autores: ["The Rust Project Contributors"],
  fonte: "https://github.com/rust-lang/rust",
  textos: [],
});
pacotes.set("Microsoft WebView2 Loader (Windows)", {
  licenca: "BSD-3-Clause",
  autores: [],
  fonte: "https://www.nuget.org/packages/Microsoft.Web.WebView2",
  textos: [readFileSync("ferramentas/webview2.txt", "utf8").trim()],
});

// Algumas bibliotecas declaram a licença, mas não trazem o texto. Usa o de uma
// irmã do mesmo projeto ou, nas MIT, o texto-padrão com os autores.
const IRMAS = { "alloc-stdlib": "alloc-no-stdlib", selectors: "cssparser" };
const corpoMit = readFileSync("LICENSE", "utf8").replace(/\r\n?/g, "\n");
const permissao = corpoMit.slice(corpoMit.indexOf("Permission is hereby granted")).trim();
for (const [nome, p] of pacotes) {
  if (p.textos.length) continue;
  const irma = IRMAS[nome.split(" ")[0]];
  if (irma) p.textos = [...pacotes].find(([n]) => n.startsWith(`${irma} `))?.[1].textos ?? [];
  else if (/\bMIT\b/.test(p.licenca)) {
    const autores = p.autores.map((a) => a.replace(/\s*<[^>]*>/g, "").trim()).join(", ");
    p.textos = [`MIT License\n\nCopyright (c) ${autores || `autores de ${nome}`}\n\n${permissao}`];
  }
}

const ordenados = [...pacotes].sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0));
const textos = new Map();
for (const [nome, p] of ordenados)
  for (const t of p.textos) textos.set(t, [...(textos.get(t) ?? []), nome]);

const linha = "=".repeat(72);
const saida = [
  "Licenças de terceiros",
  "",
  "O Caderno de horas inclui as bibliotecas abaixo. O código-fonte de cada",
  "uma está no endereço indicado. Arquivo gerado por ferramentas/licencas.mjs.",
  "",
  ...ordenados.map(([nome, p]) => {
    const autores = p.autores.map((a) => a.replace(/\s*<[^>]*>/g, "").trim()).filter(Boolean);
    return `- ${nome}\n  Licença: ${p.licenca}\n${autores.length ? `  Autores: ${autores.join(", ")}\n` : ""}  Fonte: ${p.fonte}`;
  }),
];
for (const [texto, nomes] of textos) saida.push("", linha, `Usado por: ${nomes.join(", ")}`, linha, "", texto);
writeFileSync(DESTINO, saida.join("\n") + "\n");

const semTexto = ordenados.filter(([, p]) => !p.textos.length);
console.log(`${ordenados.length} bibliotecas, ${textos.size} textos em ${DESTINO}`);
if (semTexto.length) {
  console.error("Sem texto de licença:\n" + semTexto.map(([n, p]) => `  ${n} (${p.licenca})`).join("\n"));
  process.exit(1);
}
