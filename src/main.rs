use std::collections::VecDeque;
use std::sync::{mpsc, Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

/// Representa um cliente que entrou na fila.
/// O canal `done` permite ao barbeiro avisar quando o corte terminou.
struct Customer {
    id: usize,
    done: mpsc::Sender<()>,
}

/// Dados que precisam ser acessados de forma sincronizada.
struct State {
    queue: VecDeque<Customer>,
    closed: bool,
}

/// Recursos compartilhados pelo barbeiro e por todos os clientes.
struct Shared {
    state: Mutex<State>,
    condvar: Condvar,
}

/// Thread do barbeiro: espera clientes, atende em ordem FIFO e encerra
/// somente quando a barbearia foi fechada e a fila está vazia.
fn barber(shared: Arc<Shared>) {
    println!("BARBEIRO: Barbearia aberta.");

    loop {
        // Retira um cliente da fila dentro da região crítica.
        // O bloco termina e libera o Mutex antes do corte começar.
        let customer = {
            let mut state = shared.state.lock().expect("Mutex envenenado");

            // A condição é sempre verificada em um while:
            // Condvar pode acordar sem que haja cliente (spurious wakeup).
            while state.queue.is_empty() && !state.closed {
                println!("BARBEIRO: Nenhum cliente. Vou dormir...");
                state = shared
                    .condvar
                    .wait(state)
                    .expect("Mutex envenenado durante a espera");
                println!("BARBEIRO: Acordei e vou verificar a fila.");
            }

            // Encerramento: não há mais clientes e a barbearia foi fechada.
            if state.queue.is_empty() && state.closed {
                println!("BARBEIRO: Fila vazia. Encerrando o expediente.");
                return;
            }

            let next = state.queue.pop_front().expect("Fila deveria ter cliente");
            println!(
                "BARBEIRO: Chamando cliente {}. Restam {} na espera.",
                next.id,
                state.queue.len()
            );
            next
        };

        // Simula o corte fora do Mutex. Assim, clientes podem entrar
        // na fila enquanto o barbeiro está ocupado.
        println!("BARBEIRO: Cortando o cabelo do cliente {}...", customer.id);
        thread::sleep(Duration::from_millis(900));
        println!("BARBEIRO: Corte do cliente {} finalizado.", customer.id);

        // Avisa somente ao cliente atendido.
        let _ = customer.done.send(());
    }
}

/// Thread de um cliente. Se as N cadeiras de espera estiverem ocupadas,
/// ele vai embora; caso contrário, entra na fila e aguarda seu corte.
fn customer(id: usize, shared: Arc<Shared>, waiting_chairs: usize) {
    println!("CLIENTE {id}: Chegou à barbearia.");

    let (done_tx, done_rx) = mpsc::channel::<()>();

    {
        let mut state = shared.state.lock().expect("Mutex envenenado");

        // A capacidade considera apenas quem está esperando.
        // O cliente que está na cadeira do barbeiro não está na fila.
        if state.queue.len() >= waiting_chairs {
            println!("CLIENTE {id}: Sala de espera cheia. Vou embora.");
            return;
        }

        let queue_was_empty = state.queue.is_empty();

        state.queue.push_back(Customer {
            id,
            done: done_tx,
        });

        println!(
            "CLIENTE {id}: Entrei na fila. Pessoas esperando: {} de {}.",
            state.queue.len(),
            waiting_chairs
        );

        // Se a fila estava vazia, o barbeiro pode estar dormindo.
        // A notificação é feita enquanto o estado está protegido pelo Mutex.
        if queue_was_empty {
            println!("CLIENTE {id}: Notificando o barbeiro.");
            shared.condvar.notify_one();
        }
    } // O Mutex é liberado aqui.

    println!("CLIENTE {id}: Aguardando o atendimento.");
    if done_rx.recv().is_ok() {
        println!("CLIENTE {id}: Atendimento concluído. Estou indo embora.");
    }
}

fn main() {
    // Parâmetros da simulação: uma cadeira de barbeiro e três de espera.
    let waiting_chairs = 3;
    let total_customers = 12;

    let shared = Arc::new(Shared {
        state: Mutex::new(State {
            queue: VecDeque::new(),
            closed: false,
        }),
        condvar: Condvar::new(),
    });

    // Inicia a única thread do barbeiro.
    let barber_shared = Arc::clone(&shared);
    let barber_handle = thread::spawn(move || barber(barber_shared));

    // Cria uma thread por cliente. O pequeno intervalo torna a simulação
    // mais fácil de acompanhar; a ordem exata das mensagens pode variar.
    let mut customer_handles = Vec::new();

    for id in 1..=total_customers {
        let customer_shared = Arc::clone(&shared);
        let handle = thread::spawn(move || {
            customer(id, customer_shared, waiting_chairs);
        });
        customer_handles.push(handle);

        thread::sleep(Duration::from_millis(150));
    }

    // Cada cliente que entrou espera seu atendimento terminar.
    // Clientes recusados também encerram normalmente.
    for handle in customer_handles {
        if handle.join().is_err() {
            eprintln!("AVISO: Uma thread de cliente terminou com panic.");
        }
    }

    // Todos os clientes terminaram; sinaliza o encerramento ao barbeiro.
    {
        let mut state = shared.state.lock().expect("Mutex envenenado");
        state.closed = true;
        shared.condvar.notify_one();
    }

    if barber_handle.join().is_err() {
        eprintln!("ERRO: A thread do barbeiro terminou com panic.");
    }

    println!("BARBEARIA: Expediente encerrado!");
}
