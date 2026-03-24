use clap::{Parser, Subcommand};
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use task_manager::Request;

#[derive(Parser)]
#[command(name = "client")]
#[command(about = "CLI tool to interact with task server")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Добавление задачи
    Add { task_name: String },
    
    /// Просмотр задачи
    Get { task_id: u32 },
    
    /// Удаление задачи
    Delete { task_id: u32 },
}

fn main() {
    // Парсим параметры командной строки
    let cli = Cli::parse();

    // Формируем запрос
    let request = match cli.command {
        Commands::Add { task_name } => Request::Add { task_name },
        Commands::Get { task_id } => Request::Get { task_id },
        Commands::Delete { task_id } => Request::Delete { task_id },
    };

    let mut request_json = serde_json::to_string(&request).unwrap();
    request_json.push('\n'); // Добавляем перенос строки как разделитель пакетов

    // Устанавливаем соединение с сервером
    let mut stream = TcpStream::connect("127.0.0.1:7878").expect("Cannot connect to the server");
    
    // Отправляем запрос
    stream.write_all(request_json.as_bytes()).expect("Failed to write to stream");

    // Читаем ответ
    let mut reader = BufReader::new(&stream);
    let mut response_json = String::new();
    reader.read_line(&mut response_json).expect("Failed to read from stream");

    // Выводим ответ (stdout)
    println!("{}", response_json.trim());
}