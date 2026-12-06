use std::process::Stdio;
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;
use axum::Json;
use serde::Serialize;
use tokio::io::AsyncWriteExt;
use tokio::sync::mpsc;
use axum::extract::State;

#[derive(Serialize)]
pub struct ActivateResp {
    pub ok: bool,
    pub msg: String,
}
#[derive(Clone)]

pub struct ServerState {
    pub stdin_tx: Arc<tokio::sync::RwLock<Option<mpsc::Sender<String>>>>,
}//Arc用于控制单一锁，确保是同一个共享数据

pub async fn activate_server(
    State(state): State<ServerState>,
) -> Result< Json<ActivateResp>, Box<dyn std::error::Error>> {//我反着写也没报错啊，要你管我
       // ← 新增，axum 注入
    
    {
        let guard = state.stdin_tx.read().await;
        if guard.is_some() {
            return Ok(Json(ActivateResp {
                ok: false,
                msg: "服务器已经启动了".to_string(),
            }));
        }
    } // guard 在这里 drop，读锁释放
    
    
    
    
    let mc_dir = std::env::current_exe()?
    .parent().unwrap()   // target\debug
    .parent().unwrap()   // target
    .parent().unwrap()   // neoRF-weblauncher（项目根）
    .join("minecraft-paper-server26.3");


    let mut child = Command::new("java")
    .args(["-Xms4G", "-Xmx4G", "-jar", "paper-26.3-273.jar"])
    .current_dir(&mc_dir)            // 文件夹
    .stdin(Stdio::piped())
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .spawn()?;




    let stdout = child.stdout.take().ok_or("stdout 没有管道")?;
    let stderr = child.stderr.take().ok_or("stderr 没有管道")?;
    let stdin = child.stdin.take().ok_or("stdin 没有管道")?;

    // stdin 不再共享 Mutex，交给专属写任务；返回的 tx 才是外部用的句柄
    let stdin_tx = spawn_stdin_writer(  
        stdin,
        state.clone(),
    );


    // 捕获 stdout
    tokio::spawn(async move {
        let mut lines = BufReader::new(stdout).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            println!("stdout: {}", line);
        }
    });

    // 捕获 stderr
    tokio::spawn(async move {
        let mut lines = BufReader::new(stderr).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            eprintln!("stderr: {}", line);
        }
    });
    println!("servers activated");

    // 这里把 stdin_tx 存进你的全局/服务状态，否则函数返回后句柄就丢了。
    *state.stdin_tx.write().await = Some(stdin_tx);

    Ok(Json(ActivateResp {
        ok: true,
        msg: "服务器已启动".to_string(),
    }))
}


// 写任务：内部串行写 stdin + flush，失败即退出循环
fn spawn_stdin_writer(
    mut stdin: tokio::process::ChildStdin,
    state: ServerState,
) -> mpsc::Sender<String> {
    
    let (tx, mut rx) = mpsc::channel::<String>(64); // 有界队列，天然背压
    
    tokio::spawn(async move {
        while let Some(cmd) = rx.recv().await {
            let res = async {
                stdin.write_all(cmd.as_bytes()).await?;
                stdin.write_all(b"\n").await?;
                stdin.flush().await?;
                Ok::<_, std::io::Error>(())
            }.await;
            if res.is_err() {
                // 子进程已退出 / 管道断裂：退出循环，rx 被 drop，
                // 之后所有 tx.send() 立即返回 Err，调用方统一感知离线
                break;
            }
        }
        *state.stdin_tx.write().await = None;
    });
    
    tx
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
) -> Result<Json<ActivateResp>, Box<dyn std::error::Error>> {
    let guard = state.stdin_tx.read().await;
    if guard.is_some() {
        Ok(Json(ActivateResp {
            ok: true,
            msg: "服务器正在运行".to_string(),
        }))
    } else {
        Ok(Json(ActivateResp {
            ok: false,
            msg: "服务器未启动".to_string(),
        }))
    }
}




pub async fn stop_server(
    State(state): State<ServerState>,
) -> Result<Json<ActivateResp>, Box<dyn std::error::Error>> {
    // 取 tx 的克隆，读锁立刻释放
    let tx = {
        let guard = state.stdin_tx.read().await;
        guard.as_ref().cloned()          // Option<Sender>
    };                                    // ← guard 在这里 drop，读锁释放

    let Some(tx) = tx else {
        return Ok(Json(ActivateResp {
            ok: false,
            msg: "服务器未启动".to_string(),
        }));
    };

    send_command(&tx, "stop").await?;     // ← 此时不持任何锁
    Ok(Json(ActivateResp {
        ok: true,
        msg: "服务器已发送停止指令".to_string(),
    }))
}








