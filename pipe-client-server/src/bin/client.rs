use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use clap::Parser;
use pipe_client_server::Request;

#[derive(Parser)]
#[command(name = "client")]
#[command(about = "CLI tool to interact with task server via Named Pipes")]
struct Cli {
    /// Путь к именованному каналу
    #[arg(long, default_value = "./pipe")]
    pipe_name: String,

    /// Тип запроса: add, get, delete
    #[arg(long)]
    request: String,

    /// Параметр запроса (название задачи для add, ID задачи для get/delete)
    #[arg(long)]
    parameter: Option<String>,
}

fn main() {
    let cli = Cli::parse();

    // Формируем запрос на основе параметров
    let request = match cli.request.as_str() {
        "add" => {
            let task_name = cli.parameter.expect("Parameter is required for 'add' request");
            Request::Add { task_name }
        }
        "get" => {
            let id_str = cli.parameter.expect("Parameter is required for 'get' request");
            let task_id: u32 = id_str.parse().expect("Task ID must be a number");
            Request::Get { task_id }
        }
        "delete" => {
            let id_str = cli.parameter.expect("Parameter is required for 'delete' request");
            let task_id: u32 = id_str.parse().expect("Task ID must be a number");
            Request::Delete { task_id }
        }
        _ => {
            eprintln!("Unknown request type. Use: add, get, or delete.");
            std::process::exit(1);
        }
    };

    let mut request_json = serde_json::to_string(&request).unwrap();
    request_json.push('\n');

    // Шаг 1: Открываем pipe на запись и отправляем данные.
    // Если сервер не запущен, open() может зависнуть (ждать читателя)
    {
        let mut f_out = OpenOptions::new()
            .write(true)
            .open(&cli.pipe_name)
            .expect("Failed to open pipe for writing. Is the server running?");
        f_out.write_all(request_json.as_bytes()).expect("Failed to write to pipe");
    } 
    // Важно: f_out закрывается здесь (drop). Сервер получает EOF, прекращает чтение и переходит к обработке.

    // Шаг 2: Открываем pipe на чтение и ждем ответа сервера.
    let response_json = {
        let f_in = File::open(&cli.pipe_name).expect("Failed to open pipe for reading");
        let mut reader = BufReader::new(f_in);
        let mut resp = String::new();
        reader.read_line(&mut resp).expect("Failed to read response from server");
        resp
    };

    // Выводим ответ (stdout)
    println!("{}", response_json.trim());
}