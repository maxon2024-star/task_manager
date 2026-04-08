use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use clap::Parser;
use nix::sys::stat::Mode;
use nix::unistd::mkfifo;
use pipe_client_server::{Request, Response};

#[derive(Parser)]
#[command(name = "server")]
#[command(about = "Pipe-based task server")]
struct Cli {
    /// Путь к именованному каналу
    #[arg(long, default_value = "./pipe")]
    pipe_name: String,
}

struct ServerState {
    tasks: HashMap<u32, String>,
    next_id: u32,
}

impl ServerState {
    fn new() -> Self {
        Self {
            tasks: HashMap::new(),
            next_id: 1,
        }
    }

    fn handle_request(&mut self, req: Request) -> Response {
        match req {
            Request::Add { task_name } => {
                if self.tasks.len() >= 5 {
                    return Response::fail("too many tasks");
                }
                let id = self.next_id;
                self.tasks.insert(id, task_name);
                self.next_id += 1;
                Response::success_add(id)
            }
            Request::Get { task_id } => {
                if let Some(name) = self.tasks.get(&task_id) {
                    Response::success_get_del(task_id, name.clone())
                } else {
                    Response::fail("task not found")
                }
            }
            Request::Delete { task_id } => {
                if let Some(name) = self.tasks.remove(&task_id) {
                    Response::success_get_del(task_id, name)
                } else {
                    Response::fail("task not found")
                }
            }
        }
    }
}

fn main() {
    let cli = Cli::parse();
    let pipe_path = &cli.pipe_name;

    // Удаляем старый pipe, если он остался от предыдущего запуска
    if Path::new(pipe_path).exists() {
        std::fs::remove_file(pipe_path).unwrap_or_else(|_| eprintln!("Warning: could not remove old pipe"));
    }

    // Создаем FIFO с правами чтения и записи для владельца (0600)
    mkfifo(Path::new(pipe_path), Mode::S_IRUSR | Mode::S_IWUSR)
        .expect("Failed to create named pipe");

    println!("Server is listening on pipe: {}", pipe_path);
    let mut state = ServerState::new();

    loop {
        // Шаг 1: Блокируемся, ожидая пока клиент не откроет pipe для записи.
        // Как только клиент подключится и отправит данные, мы их прочитаем.
        let request_str = {
            let f_in = File::open(pipe_path).expect("Failed to open pipe for reading");
            let mut reader = BufReader::new(f_in);
            let mut line = String::new();
            if reader.read_line(&mut line).is_err() || line.trim().is_empty() {
                continue;
            }
            line
        }; 
        // Здесь f_in выходит из области видимости (drop) и дескриптор чтения закрывается.

        let req_str = request_str.trim();
        let response = match serde_json::from_str::<Request>(req_str) {
            Ok(req) => state.handle_request(req),
            Err(e) => Response::fail(&format!("invalid JSON format: {}", e)),
        };

        let mut response_json = serde_json::to_string(&response).unwrap();
        response_json.push('\n');

        // Шаг 2: Открываем pipe на запись. Это заблокирует сервер, пока клиент не откроет pipe на чтение.
        {
            let mut f_out = OpenOptions::new()
                .write(true)
                .open(pipe_path)
                .expect("Failed to open pipe for writing");
            let _ = f_out.write_all(response_json.as_bytes());
        }
        // Здесь f_out закрывается (drop), клиент получит EOF и завершит чтение.
    }
}