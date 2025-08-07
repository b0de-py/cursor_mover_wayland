mod mouse_mover;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use mouse_mover::MouseMover;

fn main() {
    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();

    ctrlc::set_handler(move || {
        r.store(false, Ordering::SeqCst);
    })
    .expect("Erro ao configurar o manipulador de Ctrl-C");

    let center_x = 960;
    let center_y = 540;
    let radius = 200;
    let delay_ms = 10;

    let mut mover = MouseMover::new(center_x, center_y, radius, delay_ms);

    mover.start_circular_movement(running);
}