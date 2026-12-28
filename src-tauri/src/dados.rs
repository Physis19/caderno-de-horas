//! Única porta para o SQLite. Cada registro tem id único, data de alteração e
//! exclusão marcada, para que uma sincronização futura possa juntar dois PCs.

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::path::Path;

pub type Res<T> = Result<T, String>;
fn e(x: impl std::fmt::Display) -> String {
    x.to_string()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Disciplina {
    pub id: String,
    pub nome: String,
    pub arquivada: bool,
    pub segundos: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Sessao {
    pub id: String,
    pub dia: String,
    pub segundos: i64,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Andamento {
    pub disciplina_id: String,
    pub dia: String,
    pub acumulado_ms: i64,
    /// Hora em que voltou a contar; vazio quando em pausa.
    pub desde_ms: Option<i64>,
}

impl Andamento {
    pub fn total_ms(&self, agora: i64) -> i64 {
        (self.acumulado_ms + self.desde_ms.map_or(0, |d| agora - d)).max(0)
    }
}

#[derive(Serialize, Deserialize)]
struct CopiaDisciplina {
    id: String,
    nome: String,
    arquivada: bool,
    alterada_em: i64,
    excluida: bool,
}
#[derive(Serialize, Deserialize)]
struct CopiaSessao {
    id: String,
    disciplina_id: String,
    dia: String,
    segundos: i64,
    alterada_em: i64,
    excluida: bool,
}
#[derive(Serialize, Deserialize)]
struct Copia {
    formato: String,
    versao: u32,
    disciplinas: Vec<CopiaDisciplina>,
    sessoes: Vec<CopiaSessao>,
}
const FORMATO: &str = "caderno-de-horas";

pub fn agora() -> i64 {
    chrono::Utc::now().timestamp_millis()
}
pub fn hoje() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}
fn novo_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

fn validar_nome(nome: &str) -> Res<&str> {
    let n = nome.trim();
    if n.is_empty() || n.chars().count() > 60 {
        return Err("O nome precisa ter de 1 a 60 letras.".into());
    }
    Ok(n)
}
fn validar_sessao(dia: &str, segundos: i64) -> Res<()> {
    let d = chrono::NaiveDate::parse_from_str(dia, "%Y-%m-%d").map_err(|_| "Dia inválido.")?;
    if d.format("%Y-%m-%d").to_string() != dia {
        return Err("Dia inválido.".into());
    }
    if segundos < 1 {
        return Err("O tempo precisa ser maior que zero.".into());
    }
    Ok(())
}
fn validar_lancamento(dia: &str, segundos: i64) -> Res<()> {
    validar_sessao(dia, segundos)?;
    if dia > hoje().as_str() {
        return Err("Esse dia ainda não chegou.".into());
    }
    if segundos >= 86_400 {
        return Err("Uma sessão precisa ter menos de 24 horas.".into());
    }
    Ok(())
}

pub struct Banco {
    con: Connection,
}

impl Banco {
    pub fn abrir(caminho: &Path) -> Res<Self> {
        Self::preparar(Connection::open(caminho).map_err(e)?)
    }

    fn preparar(con: Connection) -> Res<Self> {
        let versao: i64 = con.query_row("PRAGMA user_version", [], |r| r.get(0)).map_err(e)?;
        if versao > 1 {
            return Err("Estes dados são de uma versão mais nova do app.".into());
        }
        if versao == 0 {
            con.execute_batch(
                "BEGIN;
                 CREATE TABLE disciplinas (
                   id TEXT PRIMARY KEY, nome TEXT NOT NULL, arquivada INTEGER NOT NULL DEFAULT 0,
                   alterada_em INTEGER NOT NULL, excluida INTEGER NOT NULL DEFAULT 0);
                 CREATE TABLE sessoes (
                   id TEXT PRIMARY KEY, disciplina_id TEXT NOT NULL REFERENCES disciplinas(id),
                   dia TEXT NOT NULL, segundos INTEGER NOT NULL,
                   alterada_em INTEGER NOT NULL, excluida INTEGER NOT NULL DEFAULT 0);
                 CREATE INDEX sessoes_por_disciplina ON sessoes(disciplina_id, dia);
                 CREATE TABLE andamento (
                   unico INTEGER PRIMARY KEY CHECK (unico = 1), disciplina_id TEXT NOT NULL REFERENCES disciplinas(id),
                   dia TEXT NOT NULL, acumulado_ms INTEGER NOT NULL, desde_ms INTEGER, visto_em INTEGER NOT NULL);
                 CREATE TABLE config (chave TEXT PRIMARY KEY, valor TEXT NOT NULL);
                 PRAGMA user_version = 1;
                 COMMIT;",
            )
            .map_err(e)?;
        }
        con.execute_batch("PRAGMA foreign_keys = ON;").map_err(e)?;
        Ok(Self { con })
    }

    pub fn config(&self, chave: &str) -> Res<Option<String>> {
        self.con
            .query_row("SELECT valor FROM config WHERE chave = ?1", [chave], |r| r.get(0))
            .optional()
            .map_err(e)
    }
    pub fn gravar_config(&self, chave: &str, valor: &str) -> Res<()> {
        self.con
            .execute("INSERT OR REPLACE INTO config VALUES (?1, ?2)", [chave, valor])
            .map_err(e)?;
        Ok(())
    }

    pub fn disciplinas(&self) -> Res<Vec<Disciplina>> {
        let mut q = self
            .con
            .prepare(
                "SELECT d.id, d.nome, d.arquivada, COALESCE(SUM(s.segundos), 0) FROM disciplinas d
                 LEFT JOIN sessoes s ON s.disciplina_id = d.id AND s.excluida = 0
                 WHERE d.excluida = 0 GROUP BY d.id ORDER BY d.nome COLLATE NOCASE",
            )
            .map_err(e)?;
        q.query_map([], |r| Ok(Disciplina { id: r.get(0)?, nome: r.get(1)?, arquivada: r.get(2)?, segundos: r.get(3)? }))
            .map_err(e)?
            .collect::<Result<_, _>>()
            .map_err(e)
    }

    /// Disciplina escolhida, se ainda existir e não estiver arquivada; senão, a primeira ativa.
    pub fn atual(&self) -> Res<Option<Disciplina>> {
        let escolhida = self.config("atual")?;
        let mut ativas: Vec<_> = self.disciplinas()?.into_iter().filter(|d| !d.arquivada).collect();
        let i = ativas.iter().position(|d| Some(&d.id) == escolhida.as_ref()).unwrap_or(0);
        Ok((!ativas.is_empty()).then(|| ativas.swap_remove(i)))
    }

    pub fn criar_disciplina(&self, nome: &str) -> Res<()> {
        let id = novo_id();
        self.con
            .execute("INSERT INTO disciplinas VALUES (?1, ?2, 0, ?3, 0)", params![id, validar_nome(nome)?, agora()])
            .map_err(e)?;
        self.gravar_config("atual", &id)
    }
    pub fn renomear_disciplina(&self, id: &str, nome: &str) -> Res<()> {
        self.con
            .execute("UPDATE disciplinas SET nome = ?2, alterada_em = ?3 WHERE id = ?1", params![id, validar_nome(nome)?, agora()])
            .map_err(e)?;
        Ok(())
    }
    pub fn arquivar_disciplina(&self, id: &str, arquivada: bool) -> Res<()> {
        self.con
            .execute("UPDATE disciplinas SET arquivada = ?2, alterada_em = ?3 WHERE id = ?1", params![id, arquivada, agora()])
            .map_err(e)?;
        if !arquivada {
            self.gravar_config("atual", id)?;
        }
        Ok(())
    }

    pub fn sessoes(&self, disciplina: &str) -> Res<Vec<Sessao>> {
        let mut q = self
            .con
            .prepare(
                "SELECT id, dia, segundos FROM sessoes WHERE disciplina_id = ?1 AND excluida = 0
                 ORDER BY dia DESC, alterada_em DESC",
            )
            .map_err(e)?;
        q.query_map([disciplina], |r| Ok(Sessao { id: r.get(0)?, dia: r.get(1)?, segundos: r.get(2)? }))
            .map_err(e)?
            .collect::<Result<_, _>>()
            .map_err(e)
    }
    fn inserir_sessao(&self, disciplina: &str, dia: &str, segundos: i64) -> Res<String> {
        let id = novo_id();
        self.con
            .execute("INSERT INTO sessoes VALUES (?1, ?2, ?3, ?4, ?5, 0)", params![id, disciplina, dia, segundos, agora()])
            .map_err(e)?;
        Ok(id)
    }
    pub fn lancar_sessao(&self, disciplina: &str, dia: &str, segundos: i64) -> Res<String> {
        validar_lancamento(dia, segundos)?;
        self.inserir_sessao(disciplina, dia, segundos)
    }
    pub fn corrigir_sessao(&self, id: &str, dia: &str, segundos: i64) -> Res<()> {
        validar_lancamento(dia, segundos)?;
        self.con
            .execute("UPDATE sessoes SET dia = ?2, segundos = ?3, alterada_em = ?4 WHERE id = ?1", params![id, dia, segundos, agora()])
            .map_err(e)?;
        Ok(())
    }
    pub fn excluir_sessao(&self, id: &str, excluida: bool) -> Res<()> {
        self.con
            .execute("UPDATE sessoes SET excluida = ?2, alterada_em = ?3 WHERE id = ?1", params![id, excluida, agora()])
            .map_err(e)?;
        Ok(())
    }

    pub fn andamento(&self) -> Res<Option<Andamento>> {
        self.con
            .query_row("SELECT disciplina_id, dia, acumulado_ms, desde_ms FROM andamento", [], |r| {
                Ok(Andamento { disciplina_id: r.get(0)?, dia: r.get(1)?, acumulado_ms: r.get(2)?, desde_ms: r.get(3)? })
            })
            .optional()
            .map_err(e)
    }
    fn gravar_andamento(&self, a: &Andamento, t: i64) -> Res<()> {
        self.con
            .execute(
                "INSERT OR REPLACE INTO andamento VALUES (1, ?1, ?2, ?3, ?4, ?5)",
                params![a.disciplina_id, a.dia, a.acumulado_ms, a.desde_ms, t],
            )
            .map_err(e)?;
        Ok(())
    }
    /// Última vez que o app confirmou que estava aberto com uma sessão em andamento.
    pub fn visto_em(&self) -> Res<Option<i64>> {
        self.con.query_row("SELECT visto_em FROM andamento", [], |r| r.get(0)).optional().map_err(e)
    }
    pub fn marcar_visto(&self, t: i64) -> Res<()> {
        self.con.execute("UPDATE andamento SET visto_em = ?1", [t]).map_err(e)?;
        Ok(())
    }

    /// Começa ou continua a contar.
    pub fn contar(&self, t: i64) -> Res<()> {
        let mut a = match self.andamento()? {
            Some(a) => a,
            None => Andamento {
                disciplina_id: self.atual()?.ok_or("Crie uma disciplina primeiro.")?.id,
                dia: hoje(),
                acumulado_ms: 0,
                desde_ms: None,
            },
        };
        a.desde_ms.get_or_insert(t);
        self.gravar_andamento(&a, t)
    }
    pub fn pausar(&self, t: i64) -> Res<()> {
        if let Some(mut a) = self.andamento()? {
            a.acumulado_ms = a.total_ms(t);
            a.desde_ms = None;
            self.gravar_andamento(&a, t)?;
        }
        Ok(())
    }
    pub fn descontar(&self, ms: i64, t: i64) -> Res<()> {
        if let Some(mut a) = self.andamento()? {
            a.acumulado_ms -= ms.min(a.total_ms(t));
            self.gravar_andamento(&a, t)?;
        }
        Ok(())
    }
    /// Transforma o andamento em sessão. Com menos de um segundo, só descarta.
    pub fn concluir(&mut self, t: i64) -> Res<Option<String>> {
        self.encerrar(t, false)
    }
    /// Encerra sem contar as horas. A sessão fica guardada como excluída, para poder desfazer.
    pub fn descartar(&mut self, t: i64) -> Res<Option<String>> {
        self.encerrar(t, true)
    }
    fn encerrar(&mut self, t: i64, excluida: bool) -> Res<Option<String>> {
        let Some(a) = self.andamento()? else { return Ok(None) };
        let segundos = a.total_ms(t) / 1000;
        self.transacao(|b| {
            let id = if segundos > 0 { Some(b.inserir_sessao(&a.disciplina_id, &a.dia, segundos)?) } else { None };
            if let (Some(id), true) = (&id, excluida) {
                b.excluir_sessao(id, true)?;
            }
            b.con.execute("DELETE FROM andamento", []).map_err(e)?;
            Ok(id)
        })
    }
    /// Desfaz a conclusão ou o descarte: a sessão volta a ficar em andamento, em pausa.
    pub fn reabrir(&mut self, id: &str, t: i64) -> Res<()> {
        if self.andamento()?.is_some() {
            return Err("Já existe uma sessão em andamento.".into());
        }
        self.transacao(|b| {
            let a = b
                .con
                .query_row("SELECT disciplina_id, dia, segundos FROM sessoes WHERE id = ?1", [id], |r| {
                    Ok(Andamento { disciplina_id: r.get(0)?, dia: r.get(1)?, acumulado_ms: r.get::<_, i64>(2)? * 1000, desde_ms: None })
                })
                .map_err(e)?;
            b.excluir_sessao(id, true)?;
            b.gravar_andamento(&a, t)
        })
    }

    fn transacao<T>(&mut self, f: impl FnOnce(&Self) -> Res<T>) -> Res<T> {
        self.con.execute_batch("BEGIN IMMEDIATE").map_err(e)?;
        match f(self).and_then(|v| self.con.execute_batch("COMMIT").map_err(e).map(|_| v)) {
            Ok(v) => Ok(v),
            Err(erro) => {
                let _ = self.con.execute_batch("ROLLBACK");
                Err(erro)
            }
        }
    }

    pub fn exportar(&self) -> Res<String> {
        let mut q = self.con.prepare("SELECT id, nome, arquivada, alterada_em, excluida FROM disciplinas").map_err(e)?;
        let disciplinas = q
            .query_map([], |r| {
                Ok(CopiaDisciplina { id: r.get(0)?, nome: r.get(1)?, arquivada: r.get(2)?, alterada_em: r.get(3)?, excluida: r.get(4)? })
            })
            .map_err(e)?
            .collect::<Result<_, _>>()
            .map_err(e)?;
        let mut q = self.con.prepare("SELECT id, disciplina_id, dia, segundos, alterada_em, excluida FROM sessoes").map_err(e)?;
        let sessoes = q
            .query_map([], |r| {
                Ok(CopiaSessao {
                    id: r.get(0)?,
                    disciplina_id: r.get(1)?,
                    dia: r.get(2)?,
                    segundos: r.get(3)?,
                    alterada_em: r.get(4)?,
                    excluida: r.get(5)?,
                })
            })
            .map_err(e)?
            .collect::<Result<_, _>>()
            .map_err(e)?;
        serde_json::to_string_pretty(&Copia { formato: FORMATO.into(), versao: 1, disciplinas, sessoes }).map_err(e)
    }

    /// Junta uma cópia aos dados atuais. Quando o mesmo registro existe dos dois
    /// lados, fica o alterado por último. Ou entra tudo, ou não entra nada.
    pub fn importar(&mut self, texto: &str) -> Res<()> {
        let c: Copia = serde_json::from_str(texto).map_err(|_| "Este arquivo não é uma cópia do Caderno de horas.")?;
        if c.formato != FORMATO || c.versao != 1 {
            return Err("Este arquivo não é compatível com esta versão do app.".into());
        }
        self.transacao(|b| {
            for d in &c.disciplinas {
                b.con
                    .execute(
                        "INSERT INTO disciplinas VALUES (?1, ?2, ?3, ?4, ?5) ON CONFLICT(id) DO UPDATE SET
                         nome = excluded.nome, arquivada = excluded.arquivada, alterada_em = excluded.alterada_em,
                         excluida = excluded.excluida WHERE excluded.alterada_em > disciplinas.alterada_em",
                        params![d.id, validar_nome(&d.nome)?, d.arquivada, d.alterada_em, d.excluida],
                    )
                    .map_err(e)?;
            }
            for s in &c.sessoes {
                validar_sessao(&s.dia, s.segundos)?;
                b.con
                    .execute(
                        "INSERT INTO sessoes VALUES (?1, ?2, ?3, ?4, ?5, ?6) ON CONFLICT(id) DO UPDATE SET
                         disciplina_id = excluded.disciplina_id, dia = excluded.dia, segundos = excluded.segundos,
                         alterada_em = excluded.alterada_em, excluida = excluded.excluida
                         WHERE excluded.alterada_em > sessoes.alterada_em",
                        params![s.id, s.disciplina_id, s.dia, s.segundos, s.alterada_em, s.excluida],
                    )
                    .map_err(e)?;
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn banco() -> Banco {
        let b = Banco::preparar(Connection::open_in_memory().unwrap()).unwrap();
        b.criar_disciplina("Cálculo").unwrap();
        b
    }
    fn total(b: &Banco) -> i64 {
        b.disciplinas().unwrap().iter().map(|d| d.segundos).sum()
    }

    #[test]
    fn conta_pausa_desconta_e_conclui() {
        let mut b = banco();
        b.contar(0).unwrap();
        b.pausar(60_000).unwrap();
        b.contar(100_000).unwrap(); // o tempo em pausa não conta
        b.descontar(30_000, 200_000).unwrap();
        assert_eq!(b.andamento().unwrap().unwrap().total_ms(200_000), 130_000);
        let id = b.concluir(200_000).unwrap().unwrap();
        assert_eq!(total(&b), 130);
        b.reabrir(&id, 200_000).unwrap();
        assert_eq!(total(&b), 0);
        assert_eq!(b.andamento().unwrap().unwrap().total_ms(999_000), 130_000);
    }

    #[test]
    fn descartar_nao_conta_e_pode_ser_desfeito() {
        let mut b = banco();
        b.contar(0).unwrap();
        b.pausar(90_000).unwrap();
        let id = b.descartar(500_000).unwrap().unwrap();
        assert!(b.andamento().unwrap().is_none());
        assert_eq!(total(&b), 0);
        b.reabrir(&id, 600_000).unwrap();
        let a = b.andamento().unwrap().unwrap();
        assert_eq!((a.total_ms(999_000), a.desde_ms), (90_000, None));
        b.concluir(700_000).unwrap().unwrap();
        assert_eq!(total(&b), 90);
    }

    #[test]
    fn descontar_nunca_deixa_negativo() {
        let mut b = banco();
        b.contar(0).unwrap();
        b.descontar(999_000, 10_000).unwrap();
        assert_eq!(b.andamento().unwrap().unwrap().total_ms(12_000), 2_000);
        assert!(b.concluir(10_000).unwrap().is_none());
        assert!(b.andamento().unwrap().is_none());
    }

    #[test]
    fn lancar_corrigir_excluir_e_validar() {
        let b = banco();
        let d = b.atual().unwrap().unwrap().id;
        let id = b.lancar_sessao(&d, "2026-01-02", 3600).unwrap();
        b.corrigir_sessao(&id, "2026-01-03", 1800).unwrap();
        assert_eq!(total(&b), 1800);
        b.excluir_sessao(&id, true).unwrap();
        assert_eq!(total(&b), 0);
        b.excluir_sessao(&id, false).unwrap();
        assert_eq!(total(&b), 1800);
        for (dia, s) in [("2999-01-01", 60), ("2026-02-30", 60), ("2026-1-2", 60), ("2026-01-02", 0), ("2026-01-02", 86_400)] {
            assert!(b.lancar_sessao(&d, dia, s).is_err(), "{dia} {s}");
        }
        assert!(b.criar_disciplina("  ").is_err());
    }

    #[test]
    fn arquivar_troca_a_atual_e_guarda_as_horas() {
        let b = banco();
        let a = b.atual().unwrap().unwrap().id;
        b.lancar_sessao(&a, "2026-01-02", 60).unwrap();
        b.arquivar_disciplina(&a, true).unwrap();
        assert!(b.atual().unwrap().is_none());
        assert!(b.contar(0).is_err());
        assert_eq!(total(&b), 60);
        b.arquivar_disciplina(&a, false).unwrap();
        assert_eq!(b.atual().unwrap().unwrap().id, a);
    }

    #[test]
    fn importar_junta_sem_duplicar_e_o_mais_novo_vence() {
        let a = banco();
        let d = a.atual().unwrap().unwrap().id;
        let id = a.lancar_sessao(&d, "2026-01-02", 60).unwrap();
        let copia = a.exportar().unwrap();
        let mut b = banco();
        b.importar(&copia).unwrap();
        b.importar(&copia).unwrap();
        assert_eq!((b.disciplinas().unwrap().len(), total(&b)), (2, 60));
        // excluída depois da cópia: importar de novo não pode ressuscitar
        std::thread::sleep(std::time::Duration::from_millis(3));
        b.excluir_sessao(&id, true).unwrap();
        b.importar(&copia).unwrap();
        assert_eq!(total(&b), 0);
    }

    #[test]
    fn importacao_invalida_nao_altera_nada() {
        let mut b = banco();
        let ruim = r#"{"formato":"caderno-de-horas","versao":1,
          "disciplinas":[{"id":"x","nome":"Nova","arquivada":false,"alterada_em":1,"excluida":false}],
          "sessoes":[{"id":"y","disciplina_id":"nao-existe","dia":"2026-01-01","segundos":5,"alterada_em":1,"excluida":false}]}"#;
        assert!(b.importar(ruim).is_err());
        assert!(b.importar("oi").is_err());
        assert_eq!(b.disciplinas().unwrap().len(), 1);
    }
}
