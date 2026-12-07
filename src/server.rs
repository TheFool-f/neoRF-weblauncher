use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use std::process::Stdio;
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWriteExt, BufReader};
use tokio::process::{ChildStdin, Command};
use tokio::sync::{RwLock, mpsc};
use tokio::task::JoinHandle;

#[derive(Serialize)]
pub struct ApiResponse {
    pub ok: bool,
    pub msg: String,
}

#[derive(Serialize)]
pub struct ApiErrorResponse {
    ok: bool,
    msg: &'static str,
}

impl ApiErrorResponse {
    fn from_internal(message: &'static str, error: Box<dyn std::error::Error>) -> Self {
        eprintln!("{message}：{error}");
        Self {
            ok: false,
            msg: message,
        }
    }
}

impl IntoResponse for ApiErrorResponse {
    fn into_response(self) -> Response {
        (StatusCode::INTERNAL_SERVER_ERROR, Json(self)).into_response()
    }
}

#[derive(Clone, Default)]
pub struct ServerState {
    process: Arc<RwLock<Option<ServerProcess>>>,
}

struct ServerProcess {
    stdin_tx: mpsc::Sender<String>,
    stdin_task: JoinHandle<()>,
    stdout_task: JoinHandle<()>,
    stderr_task: JoinHandle<()>,
}

pub async fn activate_server(
    State(state): State<ServerState>,
) -> Result<Json<ApiResponse>, ApiErrorResponse> {
    activate_server_inner(state)
        .await
        .map_err(|err| ApiErrorResponse::from_internal("启动服务器时出错", err))
}

async fn activate_server_inner(
    state: ServerState,
) -> Result<Json<ApiResponse>, Box<dyn std::error::Error>> {
    // 检查、创建和登记进程使用同一把锁，避免并发启动。
    let mut process = state.process.write().await;
    if process.is_some() {
        return Ok(Json(ApiResponse {
            ok: false,
            msg: "服务器已经启动了".to_string(),
        }));
    }

    let mc_dir = std::env::current_exe()?
        .ancestors()
        .nth(3)
        .ok_or("无法定位项目目录")?
        .join("minecraft-paper-server26.3");

    let mut child = Command::new("java")
        .args(["-Xms4G", "-Xmx4G", "-jar", "paper-26.3-273.jar"])
        .current_dir(&mc_dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()?;

    let stdout = child.stdout.take().ok_or("stdout 没有管道")?;
    let stderr = child.stderr.take().ok_or("stderr 没有管道")?;
    let stdin = child.stdin.take().ok_or("stdin 没有管道")?;

    let (stdin_tx, stdin_rx) = mpsc::channel(64);
    *process = Some(ServerProcess {
        stdin_tx,
        stdin_task: tokio::spawn(write_stdin(stdin, stdin_rx)),
        stdout_task: tokio::spawn(read_output(stdout, "stdout", |line| println!("stdout: {line}"))),
        stderr_task: tokio::spawn(read_output(stderr, "stderr", |line| eprintln!("stderr: {line}"))),
    });
    drop(process);

    // 由进程监控任务清理状态，写入任务失败时只记录管道错误。
    tokio::spawn(async move {
        match child.wait().await {
            Ok(status) => println!("Java 进程已退出：{status}"),
            Err(error) => eprintln!("等待 Java 进程退出失败：{error}"),
        }
        drop(child);

        let exited = state.process.write().await.take();
        if let Some(exited) = exited {
            exited.stdin_task.abort();
            // 继续读取两路输出，保留停止时的日志。
            let _ = tokio::join!(exited.stdout_task, exited.stderr_task);
        }
    });

    Ok(Json(ApiResponse {
        ok: true,
        msg: "服务器已启动".to_string(),
    }))
}


async fn write_stdin(mut stdin: ChildStdin, mut rx: mpsc::Receiver<String>) {
    while let Some(cmd) = rx.recv().await {
        let result = async {
            stdin.write_all(cmd.as_bytes()).await?;
            stdin.write_all(b"\n").await?;
            stdin.flush().await
        }
        .await;
        if let Err(error) = result {
            eprintln!("写入 Java stdin 失败：{error}");
            break;
        }
    }
}

async fn read_output(pipe: impl AsyncRead + Unpin, name: &str, log_line: impl Fn(&str)) {
    let mut lines = BufReader::new(pipe).lines();
    loop {
        match lines.next_line().await {
            Ok(Some(line)) => log_line(&line),
            Ok(None) => break,
            Err(error) => {
                eprintln!("读取 Java {name} 失败：{error}");
                break;
            }
        }
    }
}


// 定时任务、管理员接口：只往队列里塞字符串，不碰 stdin、不拿锁
async fn send_command(
    tx: &mpsc::Sender<String>,
    cmd: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    tx.send(cmd.to_string())
        .await
        .map_err(|_| "MC 服务器已下线，指令发送失败".into())
}


/////////////各项功能从这里开始//////////////////
pub async fn get_server_status(
    State(state): State<ServerState>,
) -> Json<ApiResponse> {
    let guard = state.process.read().await;
    if guard.is_some() {
        Json(ApiResponse {
            ok: true,
            msg: "服务器正在运行".to_string(),
        })
    } else {
        Json(ApiResponse {
            ok: false,
            msg: "服务器未启动".to_string(),
        })
    }
}


pub async fn stop_server(
    State(state): State<ServerState>,
) -> Result<Json<ApiResponse>, ApiErrorResponse> {
    stop_server_inner(state)
        .await
        .map_err(|err| ApiErrorResponse::from_internal("发送停止指令时出错", err))
}

async fn stop_server_inner(
    state: ServerState,
) -> Result<Json<ApiResponse>, Box<dyn std::error::Error>> {
    let tx = {
        let process = state.process.read().await;
        process.as_ref().map(|process| process.stdin_tx.clone())
    };

    let Some(tx) = tx else {
        return Ok(Json(ApiResponse {
            ok: false,
            msg: "服务器未启动".to_string(),
        }));
    };

    send_command(&tx, "stop").await?;
    Ok(Json(ApiResponse {
        ok: true,
        msg: "服务器已发送停止指令".to_string(),
    }))
}








