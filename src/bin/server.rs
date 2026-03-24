use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use task_manager::{Request, Response}; // Импортируем типы из нашей библиотеки

struct ServerState {
    tasks: HashMap<u32, String>,
    next_id: u32,
}

impl ServerState {
    fn new() -> Self {
        Self {
            tasks: HashMap::new(),
            next_id: 1, // id всегда растет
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

// Обрабатываем одно подключение и сразу закрываем
fn handle_client(mut stream: TcpStream, state: &mut ServerState) {
    let mut reader = BufReader::new(&stream);
    let mut line = String::new();

    // Считываем строку с JSON-запросом до символа \n
    if reader.read_line(&mut line).is_ok() {
        let line = line.trim();
        if line.is_empty() {
            return;
        }

        let response = match serde_json::from_str::<Request>(line) {
            Ok(req) => state.handle_request(req),
            Err(e) => Response::fail(&format!("invalid JSON format: {}", e)),
        };

        // Сериализуем ответ и добавляем \n для удобства парсинга клиентом
        let mut response_json = serde_json::to_string(&response).unwrap();
        response_json.push('\n');

        let _ = stream.write_all(response_json.as_bytes());
    }
}

fn main() {
    let address = "127.0.0.1:7878";
    let listener = TcpListener::bind(address).expect("Failed to bind to port");
    println!("Server is listening on {}", address);

    let mut state = ServerState::new();

    // Сервер однопоточный, принимает ровно по одному соединению
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                handle_client(stream, &mut state);
            }
            Err(e) => {
                eprintln!("Connection failed: {}", e);
            }
        }
    }
}