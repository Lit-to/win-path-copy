#![windows_subsystem = "windows"] // ウィンドウ非表示
use std::env;
use std::fs;
use std::path::PathBuf;
use const_format::concatcp;
use arboard::Clipboard;
use oshirase::{Notifier, Toast};

const DIR_NAME: &str = "[DIR_NAME]";
const FILE_NAME: &str = "[FILE_NAME]";
const DEFAULT_VALUE: &str = concatcp!(DIR_NAME, "\n", FILE_NAME);
const DEFAULT_PATH: &str = "path-config.txt";
const APP_TITLE: &str = "パスをコピー";
const APP_ID: &str = "win-path-copy";

fn format_text(directory_name:&str,file_name:&str,format:&str) -> String{
    format.replace(DIR_NAME,directory_name).replace(FILE_NAME,file_name)
}

fn copy_text(text: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut clipboard = Clipboard::new()?;
    clipboard.set_text(text)?;
    Ok(())
}

fn notice(message: &str,notifier: &Notifier) -> Result<(), Box<dyn std::error::Error>> {
    notifier.show(&Toast::new(APP_TITLE).body(message))?;
    Ok(())
}

fn main(){
    // config確認
    let current_path = match env::current_exe(){
        Ok(path)=>path,
        Err(_)=>{return;}
    };
    let notifier = match Notifier::builder(
        APP_ID,
        APP_TITLE
    ).register() {
        Ok(notifier) => notifier,
        Err(error) => {
            eprintln!("通知初期化失敗: {error}");
            return;
        }
    };

    let current_dir = current_path.parent().unwrap();
    let config_path = current_dir.join(DEFAULT_PATH);
    let config = match fs::read_to_string(config_path){
        Ok(config) => config,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound=>{
            String::from(DEFAULT_VALUE)
        }
        Err(_) => {return;}
    };


    let paths:Vec<_> = env::args_os().skip(1).map(PathBuf::from).collect::<Vec<_>>();
    if paths.is_empty(){
        return;
    }
    let directory_name = paths[0]
        .parent()
        .and_then(|p| p.to_str())
        .unwrap_or("");

    let file_name = paths[0]
        .file_name()
        .and_then(|p| p.to_str())
        .unwrap_or("");

    let completed_text = format_text(directory_name,file_name,&config);
    match notice(&completed_text,&notifier) {
        Ok(())=>{}
        Err(_)=>{return;}
    };
    match copy_text(&completed_text) {
        Ok(()) => {}
        Err(_)=>return,
    };
}


