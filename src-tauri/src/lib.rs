mod bandeja;
mod comandos;
mod dados;
mod vigia;

use dados::{agora, Banco, Res};
use std::{sync::Mutex, time::Duration};
use tauri::{AppHandle, Emitter, Manager, WindowEvent};
use vigia::Vigia;

pub struct Nucleo {
    banco: Banco,
    vigia: Vigia,
}

/// O que o ícone da barra mostra.
#[derive(Clone, PartialEq)]
pub struct Quadro {
    /// Disciplina e segundos contados.
    sessao: Option<(String, i64)>,
    contando: bool,
}

impl Nucleo {
    fn limite_min(&self) -> i64 {
        self.banco.config("limite_min").ok().flatten().and_then(|v| v.parse().ok()).unwrap_or(15)
    }

    fn contando(&self) -> bool {
        matches!(self.banco.andamento(), Ok(Some(a)) if a.desde_ms.is_some())
    }

    /// Devolve `true` quando a pessoa voltou de uma ausência.
    fn observar(&mut self, t: i64) -> bool {
        if !self.contando() {
            return false;
        }
        // sem suporte no sistema, a inatividade é ignorada; a suspensão ainda é percebida
        let ocioso = user_idle::UserIdle::get_time().map_or(0, |i| i.as_milliseconds() as i64);
        let limite = Some(self.limite_min() * 60_000).filter(|l| *l > 0);
        self.vigia.observar(t, ocioso, limite)
    }

    fn quadro(&self) -> Res<Quadro> {
        let a = self.banco.andamento()?;
        let nome = |id: &str| -> Res<String> {
            Ok(self.banco.disciplinas()?.into_iter().find(|d| d.id == id).map_or(String::new(), |d| d.nome))
        };
        Ok(Quadro {
            contando: a.as_ref().is_some_and(|a| a.desde_ms.is_some()),
            sessao: a.map(|a| Ok::<_, String>((nome(&a.disciplina_id)?, a.total_ms(agora()) / 1000))).transpose()?,
        })
    }
}

pub fn mostrar_janela(app: &AppHandle) {
    if let Some(j) = app.get_webview_window("main") {
        let _ = j.show();
        let _ = j.unminimize();
        let _ = j.set_focus();
    }
}

fn vigiar(app: AppHandle) {
    std::thread::spawn(move || {
        // uma volta por segundo, para o tempo na barra; o resto não precisa de tanta pressa
        let mut voltas = 0u32;
        loop {
            let voltou = voltas % 5 == 0 && {
                let estado = app.state::<Mutex<Nucleo>>();
                let mut n = estado.lock().unwrap();
                let t = agora();
                let voltou = n.observar(t);
                if voltas % 30 == 0 && n.contando() {
                    let _ = n.banco.marcar_visto(n.vigia.ausente_desde().unwrap_or(t));
                }
                voltou
            };
            if voltou {
                let _ = app.emit("mudou", ());
                mostrar_janela(&app);
            }
            if let Ok(q) = comandos::quadro(&app) {
                bandeja::atualizar(&app, q);
            }
            // acorda na virada do segundo, para o atraso de cada volta não se acumular
            std::thread::sleep(Duration::from_millis(1000 - agora().rem_euclid(1000) as u64));
            // logo ao abrir, confere mais rápido se o ícone apareceu na barra
            if voltas < 5 || voltas % 5 == 0 {
                bandeja::consertar(&app);
            }
            voltas = voltas.wrapping_add(1);
        }
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| mostrar_janela(app)))
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let pasta = app.path().app_data_dir()?;
            std::fs::create_dir_all(&pasta)?;
            let banco = Banco::abrir(&pasta.join("caderno.sqlite"))?;
            let mut vigia = Vigia::default();
            // se o app foi fechado à força enquanto contava, a lacuna vira pergunta
            vigia.reiniciar(banco.visto_em()?.unwrap_or_else(agora));
            app.manage(Mutex::new(Nucleo { banco, vigia }));
            if let Err(erro) = bandeja::criar(app.handle(), comandos::quadro(app.handle())?) {
                eprintln!("ícone da barra indisponível: {erro}");
            }
            vigiar(app.handle().clone());
            Ok(())
        })
        .on_window_event(|janela, ev| {
            // durante uma sessão, fechar só esconde; o cronômetro continua
            if let WindowEvent::CloseRequested { api, .. } = ev {
                let app = janela.app_handle();
                let em_sessao = comandos::quadro(app).is_ok_and(|q| q.sessao.is_some());
                if em_sessao && app.try_state::<bandeja::Bandeja>().is_some() {
                    api.prevent_close();
                    let _ = janela.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            comandos::carregar,
            comandos::criar_disciplina,
            comandos::renomear_disciplina,
            comandos::arquivar_disciplina,
            comandos::escolher_disciplina,
            comandos::lancar_sessao,
            comandos::corrigir_sessao,
            comandos::excluir_sessao,
            comandos::contar,
            comandos::pausar,
            comandos::concluir,
            comandos::descartar,
            comandos::reabrir,
            comandos::responder_ausencia,
            comandos::definir_limite,
            comandos::exportar,
            comandos::importar,
        ])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o aplicativo");
}
