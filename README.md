# Как запускать и тестировать
### В первом окне терминала запустите сервер:

```Bash
cargo run --bin server
```
### Во втором окне терминала используйте клиент:

```Bash
# Добавление задачи
cargo run --bin client -- add "sample task name"
```
### Выведет: {"response_status":"success","task_id":1}

# Просмотр задачи
```
cargo run --bin client -- get 1
```
### Выведет: {"response_status":"success","task_id":1,"task_name":"sample task name"}

# Удаление задачи
```
cargo run --bin client -- delete 1
```
### Выведет: {"response_status":"success","task_id":1,"task_name":"sample task name"}

# Ошибка при просмотре удаленной задачи
```
cargo run --bin client -- get 1
```
### Выведет: {"response_status":"fail","message":"task not found"}
