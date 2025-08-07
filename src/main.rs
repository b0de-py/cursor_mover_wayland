use std::io::{self, BufRead};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

mod mouse_mover;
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
    let mut is_running = false;

    println!("Digite 'start' para começar a mover o cursor e 'stop' para parar.");
    println!("Pressione Ctrl+C para sair do programa.");

    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let line = line.unwrap().trim().to_lowercase();
        match line.as_str() {
            "start" => {
                if !is_running {
                    is_running = true;
                    let running_clone = running.clone();
                    thread::spawn(move || {
                        mover.start_circular_movement(running_clone);
                    });
                    println!("Movimento iniciado.");
                } else {
                    println!("O movimento já está em execução.");
                }
            }
            "stop" => {
                if is_running {
                    is_running = false;
                    running.store(false, Ordering::SeqCst);
                    println!("Movimento parado.");
                } else {
                    println!("O movimento não está em execução.");
                }
            }
            _ => {
                println!("Comando não reconhecido. Use 'start' ou 'stop'.");
            }
        }

        if !running.load(Ordering::SeqCst) {
            break;
        }
    }
}