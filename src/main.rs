use enigo::{Enigo, MouseControllable};
use std::{thread, time};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

fn main() {
    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();

    ctrlc::set_handler(move || {
        r.store(false, Ordering::SeqCst);
    })
    .expect("Erro ao configurar o manipulador de Ctrl-C");

    let mut enigo = Enigo::new();

    // Valores fixos para o centro e o raio, já que não estamos usando X11 para obter as dimensões.
    let center_x = 960;
    let center_y = 540;
    let radius = 200;

    let delay = time::Duration::from_millis(10);
    let mut angle: f64 = 0.0; // Tipo f64 é explícito aqui para resolver o erro

    println!("Iniciando movimentação circular do cursor. Pressione Ctrl+C para parar.");

    while running.load(Ordering::SeqCst) {
        let x = center_x + (radius as f64 * angle.cos()) as i32;
        let y = center_y + (radius as f64 * angle.sin()) as i32;

        enigo.mouse_move_to(x, y);

        angle += 0.05;
        if angle > 360.0 {
            angle = 0.0;
        }

        thread::sleep(delay);
    }

    println!("Movimentação parada. Até a próxima!");
}