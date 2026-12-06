use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;
use axum::Json;
use serde::Serialize;


#[derive(Serialize)]
struct ActivateResp {
    ok: bool,
    msg: String,
}


pub async fn activate_server() -> Result< Json<ActivateResp>, Box<dyn std::error::Error>> {//我反着写也没报错啊，要你管我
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
    Ok(Json(ActivateResp {
        ok: true,
        msg: "服务器已启动".to_string(),
    }))
}
//pub async fn run_command