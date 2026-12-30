#![windows_subsystem = "windows"] // ウィンドウ非表示
use std::env;
use std::fs;
use std::path::PathBuf;
use const_format::concatcp;
use arboard::Clipboard;
use oshirase::{Notifier, Toast};
use std::collections::HashMap;

struct ConfigKeys {
    separator: &'static str,
    is_available_notification: &'static str,
}
struct FilePath{
    directory_name:String,
    file_name:String,
}

const CONFIG_KEYS: ConfigKeys = ConfigKeys {
    separator: "separator_string",
    is_available_notification: "is_available_notification",
};


const DIR_NAME: &str = "[DIR_NAME]";
const FILE_NAME: &str = "[FILE_NAME]";
const DEFAULT_MESSAGE_FORMAT: &str = concatcp!(DIR_NAME, "\n", FILE_NAME);
const DEFAULT_CONFIG: &str = include_str!("../config/default_config.json");
const MESSAGE_PATH: &str = "message.txt";
const CONFIG_PATH: &str = "config.json";
const APP_TITLE: &str = "パスをコピー";
const APP_ID: &str = "win-path-copy";

struct Config{
    separator: String,
    is_available_notification: bool,
}

fn format_text(directory_name:&str,file_name:&str,format:&str) -> String{
    format.replace(DIR_NAME,directory_name).replace(FILE_NAME,file_name)
}

fn copy_text(text: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut clipboard = Clipboard::new()?;
    clipboard.set_text(text)?;
    Ok(())
}

fn notice(message: &str) -> Result<(), Box<dyn std::error::Error>> {
    let notifier = Notifier::builder(APP_ID,APP_TITLE).register()?;
    notifier.show(&Toast::new(APP_TITLE).body(message))?;
    Ok(())
}

fn parse_config(buffer:&str)->Result<Config,Box<dyn std::error::Error>>{
    let entries:HashMap<String, serde_json::Value> = serde_json::from_str(buffer)?;
    let separator = entries[CONFIG_KEYS.separator].as_str().ok_or(std::io::Error::from(std::io::ErrorKind::InvalidData))?;
    let is_available_notification = entries[CONFIG_KEYS.is_available_notification].as_bool().ok_or(std::io::Error::from(std::io::ErrorKind::InvalidData))?;
    Ok(Config {
        separator : separator.to_string(),
        is_available_notification : is_available_notification,
    })
}

fn fetch_config()->Result<Config,std::io::Error>{
    //デフォルト値の読み込み
    let default_config = parse_config(DEFAULT_CONFIG).unwrap();

    // config確認
    let current_path = env::current_exe()?;
    let current_dir = current_path.parent().unwrap();
    let path = current_dir.join(CONFIG_PATH);
    let buffer = match fs::read_to_string(path){
        Ok(content) => content,
        Err(_) => DEFAULT_CONFIG.to_string(),
    };
    Ok(match parse_config(&buffer){
        Ok(ret_val)=>ret_val,
        Err(_)=>default_config,
    })
}

fn fetch_message_format()->Result<String,std::io::Error>{
    let current_path = env::current_exe()?;
    let current_dir = current_path.parent().unwrap();
    let message_path = current_dir.join(MESSAGE_PATH);
    Ok(match fs::read_to_string(message_path){
        Ok(ret_val) => ret_val,
        Err(_)=>DEFAULT_MESSAGE_FORMAT.to_string()
    })
}

fn fetch_path(paths:Vec<PathBuf>)->FilePath{
    let directory_name = paths[0]
        .parent()
        .and_then(|p| p.to_str())
        .unwrap_or("");
    let file_name = paths[0]
        .file_name()
        .and_then(|p| p.to_str())
        .unwrap_or("");
    FilePath { directory_name:directory_name.to_string(), file_name:file_name.to_string() }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let paths:Vec<_> = env::args_os().skip(1).map(PathBuf::from).collect::<Vec<_>>();
    if paths.is_empty(){
        return Ok(());
    }
    // 設定関連のファイル読み込み
    let message_format = fetch_message_format()?;
    let config = fetch_config()?;

    // パス情報の取得
    let file_path = fetch_path(paths);

    // パス情報のフォーマット
    let mut completed_text = format_text(&file_path.directory_name.to_string(),&file_path.file_name.to_string(),&message_format);
    completed_text = completed_text.replace("\\", &config.separator);
    
    //Windows通知呼び出し
    if config.is_available_notification{
        notice(&completed_text)?;
    }

    //クリップボードへのコピー
    copy_text(&completed_text)?;
    Ok(())
}


