use std::io::{self, BufRead};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::process;

mod mouse_mover;
use mouse_mover::MouseMover;

fn main() {
    // Variável principal para controlar a execução geral e o loop de entrada.
    let program_running = Arc::new(AtomicBool::new(true));
    let ctrlc_clone = program_running.clone();

    // Configura o handler para o Ctrl+C.
    // Ele agora sinaliza para o loop principal que o programa deve parar.
    ctrlc::set_handler(move || {
        println!("Capturado Ctrl+C. Parando programa...");
        ctrlc_clone.store(false, Ordering::SeqCst);
        // Usamos um exit do sistema para garantir que o programa pare.
        process::exit(0);
    })
    .expect("Erro ao configurar o manipulador de Ctrl-C");

    let center_x = 960;
    let center_y = 540;
    let radius = 200;
    let delay_ms = 10;

    // Variável de controle para o movimento do mouse.
    let mouse_moving = Arc::new(AtomicBool::new(false));

    println!("Digite 'start' para começar a mover o cursor e 'stop' para parar.");
    println!("Pressione Ctrl+C para sair do programa.");

    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        if !program_running.load(Ordering::SeqCst) {
            // Se o Ctrl+C foi pressionado, saímos do loop de entrada.
            // Isso encerra o programa de forma limpa.
            break;
        }

        let line = line.unwrap().trim().to_lowercase();
        match line.as_str() {
            "start" => {
                // Checamos se o movimento já está ativo.
                if mouse_moving.load(Ordering::SeqCst) {
                    println!("O movimento já está em execução.");
                    continue;
                }
                
                // Ativamos a flag de movimento e clonamos para a nova thread.
                mouse_moving.store(true, Ordering::SeqCst);
                let thread_moving_clone = mouse_moving.clone();

                thread::spawn(move || {
                    let mut mover = MouseMover::new(center_x, center_y, radius, delay_ms);
                    mover.start_circular_movement(thread_moving_clone);
                });
                
                println!("Movimento iniciado.");
            }
            "stop" => {
                // Se o movimento estiver ativo, sinalizamos para parar.
                if mouse_moving.load(Ordering::SeqCst) {
                    mouse_moving.store(false, Ordering::SeqCst);
                    println!("Movimento parado.");
                } else {
                    println!("O movimento não está em execução.");
                }
            }
            _ => {
                println!("Comando não reconhecido. Use 'start' ou 'stop'.");
            }
        }
    }
    println!("Programa encerrado com sucesso.");
}