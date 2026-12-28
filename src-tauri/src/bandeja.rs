//! Ícone na barra do sistema: luminária acesa quando está contando.

use crate::{comandos, mostrar_janela, Quadro};
use std::sync::Mutex;
use tauri::{
    image::Image,
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{TrayIcon, TrayIconBuilder},
    AppHandle, Manager, Wry,
};

pub struct Bandeja {
    icone: TrayIcon,
    tempo: MenuItem<Wry>,
    contar: MenuItem<Wry>,
    concluir: MenuItem<Wry>,
    ultimo: Mutex<Quadro>,
}

fn imagem(acesa: bool) -> Image<'static> {
    if acesa {
        tauri::include_image!("icons/bandeja-acesa.png")
    } else {
        tauri::include_image!("icons/bandeja-apagada.png")
    }
}

struct Textos {
    /// No menu e ao passar o mouse.
    tempo: String,
    botao: &'static str,
    /// Ao lado do ícone. O Windows não mostra.
    titulo: String,
}

fn textos(q: &Quadro) -> Textos {
    let Some((nome, seg)) = &q.sessao else {
        return Textos { tempo: "Nenhuma sessão em andamento".into(), botao: "Começar a estudar", titulo: String::new() };
    };
    let (h, min, s) = (seg / 3600, seg / 60 % 60, seg % 60);
    let titulo = if h > 0 { format!("{h}:{min:02}:{s:02}") } else { format!("{min:02}:{s:02}") };
    let (botao, pausa) = if q.contando { ("Pausar", "") } else { ("Continuar", " (em pausa)") };
    Textos { tempo: format!("{nome}: {titulo}{pausa}"), botao, titulo }
}

/// O ícone já nasce no estado certo: em barras antigas do Linux, trocar a imagem
/// enquanto ele está sendo encaixado pode deixá-lo invisível.
pub fn criar(app: &AppHandle, q: Quadro) -> tauri::Result<()> {
    let t = textos(&q);
    let tempo = MenuItem::with_id(app, "tempo", &t.tempo, false, None::<&str>)?;
    let contar = MenuItem::with_id(app, "contar", t.botao, true, None::<&str>)?;
    let concluir = MenuItem::with_id(app, "concluir", "Concluir sessão", q.sessao.is_some(), None::<&str>)?;
    let abrir = MenuItem::with_id(app, "abrir", "Abrir", true, None::<&str>)?;
    let sair = MenuItem::with_id(app, "sair", "Sair", true, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[&tempo, &contar, &concluir, &PredefinedMenuItem::separator(app)?, &abrir, &sair],
    )?;
    let icone = TrayIconBuilder::with_id("principal")
        .icon(imagem(q.contando))
        .title(&t.titulo)
        .tooltip(&t.tempo)
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, ev| match ev.id().as_ref() {
            "contar" => comandos::alternar_pela_bandeja(app),
            "concluir" => comandos::concluir_pela_bandeja(app),
            "abrir" => mostrar_janela(app),
            "sair" => comandos::sair(app),
            _ => {}
        })
        .build(app)?;
    app.manage(Bandeja { icone, tempo, contar, concluir, ultimo: Mutex::new(q) });
    Ok(())
}

/// Só mexe no menu quando algo visível mudou. Não chame com o núcleo travado.
pub fn atualizar(app: &AppHandle, q: Quadro) {
    let Some(b) = app.try_state::<Bandeja>() else { return };
    let anterior = {
        let mut ultimo = b.ultimo.lock().unwrap();
        if *ultimo == q {
            return;
        }
        std::mem::replace(&mut *ultimo, q.clone())
    };
    let (antes, t) = (textos(&anterior), textos(&q));
    if antes.tempo != t.tempo {
        let _ = b.tempo.set_text(&t.tempo);
        let _ = b.icone.set_tooltip(Some(&t.tempo));
    }
    if antes.botao != t.botao {
        let _ = b.contar.set_text(t.botao);
    }
    if anterior.sessao.is_some() != q.sessao.is_some() {
        let _ = b.concluir.set_enabled(q.sessao.is_some());
    }
    if antes.titulo != t.titulo {
        let _ = b.icone.set_title(Some(&t.titulo));
    }
    if anterior.contando != q.contando {
        let _ = b.icone.set_icon(Some(imagem(q.contando)));
    }
}

/// Em barras antigas do Linux (X11), a biblioteca de ícones às vezes deixa o ícone
/// encaixado, mas sem exibi-lo. Esconder e mostrar de novo resolve.
#[cfg(target_os = "linux")]
pub fn consertar(app: &AppHandle) {
    let (envia, recebe) = std::sync::mpsc::channel();
    let pedido = app.run_on_main_thread(move || {
        let _ = envia.send(invisivel());
    });
    if pedido.is_err() || !recebe.recv().unwrap_or(false) {
        return;
    }
    if let Some(b) = app.try_state::<Bandeja>() {
        let _ = b.icone.set_visible(false);
        std::thread::sleep(std::time::Duration::from_millis(200));
        let _ = b.icone.set_visible(true);
    }
}
#[cfg(not(target_os = "linux"))]
pub fn consertar(_: &AppHandle) {}

/// Há uma barra antiga ativa e o ícone não está à vista nela? Só na thread principal.
#[cfg(target_os = "linux")]
fn invisivel() -> bool {
    use gtk::{glib::prelude::*, prelude::*};
    use x11::xlib;
    gtk::Window::list_toplevels().into_iter().any(|w| {
        if w.type_().name() != "GtkTrayIcon" {
            return false;
        }
        let Some(janela) = w.window().and_then(|j| j.downcast::<gdkx11::X11Window>().ok()) else {
            return false;
        };
        // SAFETY: a conexão é a do próprio GTK, usada na thread dele, e a janela é nossa e está viva.
        unsafe {
            let d = gdkx11::ffi::gdk_x11_get_default_xdisplay() as *mut xlib::Display;
            let tela = xlib::XDefaultScreen(d);
            let nome = std::ffi::CString::new(format!("_NET_SYSTEM_TRAY_S{tela}")).unwrap();
            let barra = xlib::XInternAtom(d, nome.as_ptr(), xlib::False);
            if xlib::XGetSelectionOwner(d, barra) == 0 {
                return false;
            }
            let mut a: xlib::XWindowAttributes = std::mem::zeroed();
            xlib::XGetWindowAttributes(d, janela.xid(), &mut a) != 0 && a.map_state != xlib::IsViewable
        }
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    fn em(seg: i64, contando: bool) -> Textos {
        textos(&Quadro { sessao: Some(("Cálculo".into(), seg)), contando })
    }

    #[test]
    fn titulo_e_menu_mostram_segundos() {
        assert_eq!(em(7, true).titulo, "00:07");
        assert_eq!(em(3599, true).titulo, "59:59");
        assert_eq!(em(3661, true).titulo, "1:01:01");
        assert_eq!(em(3661, true).tempo, "Cálculo: 1:01:01");
        assert_eq!(em(60, false).tempo, "Cálculo: 01:00 (em pausa)");
    }

    #[test]
    fn sem_sessao_nao_ha_titulo() {
        assert_eq!(textos(&Quadro { sessao: None, contando: false }).titulo, "");
    }
}
