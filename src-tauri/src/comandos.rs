//! O que a interface e o ícone da barra podem pedir. Toda mudança devolve o estado completo.

use crate::{
    bandeja,
    dados::{agora, Andamento, Disciplina, Res, Sessao},
    mostrar_janela, Nucleo, Quadro,
};
use serde::Serialize;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;

type Estado<'a> = State<'a, Mutex<Nucleo>>;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Tudo {
    disciplinas: Vec<Disciplina>,
    atual: Option<String>,
    sessoes: Vec<Sessao>,
    andamento: Option<Andamento>,
    ausencia_ms: Option<i64>,
    limite_min: i64,
}

fn tudo(n: &Nucleo) -> Res<Tudo> {
    let andamento = n.banco.andamento()?;
    let atual = match &andamento {
        Some(a) => Some(a.disciplina_id.clone()),
        None => n.banco.atual()?.map(|d| d.id),
    };
    Ok(Tudo {
        disciplinas: n.banco.disciplinas()?,
        sessoes: atual.as_deref().map_or(Ok(vec![]), |id| n.banco.sessoes(id))?,
        atual,
        andamento,
        ausencia_ms: n.vigia.pendente.map(|(i, f)| f - i),
        limite_min: n.limite_min(),
    })
}

/// Aplica a mudança, solta a trava e só então atualiza o ícone da barra.
fn mudar<T>(app: &AppHandle, f: impl FnOnce(&mut Nucleo) -> Res<T>) -> Res<(T, Tudo)> {
    let (r, t, q) = {
        let estado = app.state::<Mutex<Nucleo>>();
        let mut n = estado.lock().unwrap();
        let r = f(&mut n)?;
        (r, tudo(&n)?, n.quadro()?)
    };
    bandeja::atualizar(app, q);
    Ok((r, t))
}

/// Antes de pausar ou concluir, vê se há uma ausência a resolver primeiro.
fn ausencia_primeiro(n: &mut Nucleo) -> bool {
    n.observar(agora());
    n.vigia.pendente.is_some()
}
fn contar_em(n: &mut Nucleo) -> Res<()> {
    let t = agora();
    n.banco.contar(t)?;
    n.vigia.reiniciar(t);
    Ok(())
}
fn pausar_em(n: &mut Nucleo) -> Res<()> {
    if ausencia_primeiro(n) { Ok(()) } else { n.banco.pausar(agora()) }
}
fn concluir_em(n: &mut Nucleo) -> Res<Option<String>> {
    if ausencia_primeiro(n) { Ok(None) } else { n.banco.concluir(agora()) }
}

#[tauri::command]
pub fn carregar(estado: Estado) -> Res<Tudo> {
    tudo(&estado.lock().unwrap())
}
#[tauri::command]
pub fn criar_disciplina(app: AppHandle, nome: String) -> Res<Tudo> {
    Ok(mudar(&app, |n| n.banco.criar_disciplina(&nome))?.1)
}
#[tauri::command]
pub fn renomear_disciplina(app: AppHandle, id: String, nome: String) -> Res<Tudo> {
    Ok(mudar(&app, |n| n.banco.renomear_disciplina(&id, &nome))?.1)
}
#[tauri::command]
pub fn arquivar_disciplina(app: AppHandle, id: String, arquivada: bool) -> Res<Tudo> {
    Ok(mudar(&app, |n| n.banco.arquivar_disciplina(&id, arquivada))?.1)
}
#[tauri::command]
pub fn escolher_disciplina(app: AppHandle, id: String) -> Res<Tudo> {
    Ok(mudar(&app, |n| n.banco.gravar_config("atual", &id))?.1)
}
#[tauri::command]
pub fn lancar_sessao(app: AppHandle, disciplina_id: String, dia: String, segundos: i64) -> Res<(String, Tudo)> {
    mudar(&app, |n| n.banco.lancar_sessao(&disciplina_id, &dia, segundos))
}
#[tauri::command]
pub fn corrigir_sessao(app: AppHandle, id: String, dia: String, segundos: i64) -> Res<Tudo> {
    Ok(mudar(&app, |n| n.banco.corrigir_sessao(&id, &dia, segundos))?.1)
}
#[tauri::command]
pub fn excluir_sessao(app: AppHandle, id: String, excluida: bool) -> Res<Tudo> {
    Ok(mudar(&app, |n| n.banco.excluir_sessao(&id, excluida))?.1)
}
#[tauri::command]
pub fn contar(app: AppHandle) -> Res<Tudo> {
    Ok(mudar(&app, contar_em)?.1)
}
#[tauri::command]
pub fn pausar(app: AppHandle) -> Res<Tudo> {
    Ok(mudar(&app, pausar_em)?.1)
}
#[tauri::command]
pub fn concluir(app: AppHandle) -> Res<(Option<String>, Tudo)> {
    mudar(&app, concluir_em)
}
#[tauri::command]
pub fn descartar(app: AppHandle) -> Res<(Option<String>, Tudo)> {
    mudar(&app, |n| n.banco.descartar(agora()))
}
#[tauri::command]
pub fn reabrir(app: AppHandle, id: String) -> Res<Tudo> {
    Ok(mudar(&app, |n| n.banco.reabrir(&id, agora()))?.1)
}
#[tauri::command]
pub fn responder_ausencia(app: AppHandle, descontar: bool) -> Res<Tudo> {
    Ok(mudar(&app, |n| {
        let t = agora();
        if let (Some((i, f)), true) = (n.vigia.pendente, descontar) {
            n.banco.descontar(f - i, t)?;
        }
        n.vigia.reiniciar(t);
        Ok(())
    })?
    .1)
}
#[tauri::command]
pub fn definir_limite(app: AppHandle, minutos: i64) -> Res<Tudo> {
    if ![0, 15, 30, 60].contains(&minutos) {
        return Err("Tempo inválido.".into());
    }
    Ok(mudar(&app, |n| n.banco.gravar_config("limite_min", &minutos.to_string()))?.1)
}

/// `false` quando a pessoa cancela a escolha do arquivo.
#[tauri::command]
pub async fn exportar(app: AppHandle) -> Res<bool> {
    let nome = format!("caderno-de-horas-{}.json", crate::dados::hoje());
    let Some(arquivo) = app.dialog().file().add_filter("Cópia dos dados", &["json"]).set_file_name(nome).blocking_save_file() else {
        return Ok(false);
    };
    let texto = app.state::<Mutex<Nucleo>>().lock().unwrap().banco.exportar()?;
    std::fs::write(arquivo.into_path().map_err(|x| x.to_string())?, texto).map_err(|x| x.to_string())?;
    Ok(true)
}
#[tauri::command]
pub async fn importar(app: AppHandle) -> Res<Option<Tudo>> {
    let Some(arquivo) = app.dialog().file().add_filter("Cópia dos dados", &["json"]).blocking_pick_file() else {
        return Ok(None);
    };
    let texto = std::fs::read_to_string(arquivo.into_path().map_err(|x| x.to_string())?).map_err(|x| x.to_string())?;
    Ok(Some(mudar(&app, |n| n.banco.importar(&texto))?.1))
}

/// Pela barra, a janela pode estar escondida: avisa a interface e a mostra se houver algo a resolver.
fn pela_bandeja<T>(app: &AppHandle, f: impl FnOnce(&mut Nucleo) -> Res<T>) {
    match mudar(app, f) {
        Ok((_, t)) => {
            if t.ausencia_ms.is_some() {
                mostrar_janela(app);
            }
            let _ = app.emit("mudou", ());
        }
        Err(_) => mostrar_janela(app),
    }
}
pub fn alternar_pela_bandeja(app: &AppHandle) {
    pela_bandeja(app, |n| {
        if n.banco.andamento()?.is_some_and(|a| a.desde_ms.is_some()) { pausar_em(n) } else { contar_em(n) }
    })
}
pub fn concluir_pela_bandeja(app: &AppHandle) {
    pela_bandeja(app, concluir_em)
}
/// Sair pausa a sessão, a menos que haja uma ausência sem resposta.
pub fn sair(app: &AppHandle) {
    match mudar(app, pausar_em) {
        Ok((_, t)) if t.ausencia_ms.is_some() => {
            mostrar_janela(app);
            let _ = app.emit("mudou", ());
        }
        _ => app.exit(0),
    }
}
pub fn quadro(app: &AppHandle) -> Res<Quadro> {
    app.state::<Mutex<Nucleo>>().lock().unwrap().quadro()
}
