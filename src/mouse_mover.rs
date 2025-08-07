use enigo::{Enigo, MouseControllable};
use std::{thread, time};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

pub struct MouseMover {
    enigo: Enigo,
    center_x: i32,
    center_y: i32,
    radius: i32,
    delay: time::Duration,
}

impl MouseMover {
    pub fn new(center_x: i32, center_y: i32, radius: i32, delay_ms: u64) -> Self {
        MouseMover {
            enigo: Enigo::new(),
            center_x,
            center_y,
            radius,
            delay: time::Duration::from_millis(delay_ms),
        }
    }

    pub fn start_circular_movement(&mut self, running: Arc<AtomicBool>) {
        let mut angle: f64 = 0.0;
        println!("Iniciando movimentação circular do cursor. Pressione Ctrl+C para parar.");
        while running.load(Ordering::SeqCst) {
            let x = self.center_x + (self.radius as f64 * angle.cos()) as i32;
            let y = self.center_y + (self.radius as f64 * angle.sin()) as i32;
            self.enigo.mouse_move_to(x, y);
            angle += 0.05;
            if angle > 360.0 {
                angle = 0.0;
            }
            thread::sleep(self.delay);
        }
        println!("Movimentação parada. Até a próxima!");
    }
}