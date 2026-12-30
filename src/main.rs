#![windows_subsystem = "windows"] // ウィンドウ非表示
use std::env;
use std::fs;
use std::path::PathBuf;
use const_format::concatcp;
use arboard::Clipboard;
use oshirase::{Notifier, Toast};
use std::collections::HashMap;

/// Config設定値型
struct ConfigKeys {
    separator: &'static str,
    is_available_notification: &'static str,
}

/// ファイルパス
/// -   ``directory_name``:フォルダ名
/// -   ``file_name``:ファイル名
struct FilePath{
    directory_name:String,
    file_name:String,
}
/// Config設定値構造体
/// -   ``separator``:区切り文字
/// -   ``is_available_notification``:通知が有効かどうか
struct Config{
    separator: String,
    is_available_notification: bool,
}

/// Configファイルから抜き出すキー一覧
/// -   ``separator``:区切り文字
/// -   ``is_available_notification``:通知が有効かどうか
const CONFIG_KEYS: ConfigKeys = ConfigKeys {
    separator: "separator_string",
    is_available_notification: "is_available_notification",
};


// メッセージフォーマットのフォルダ名置換対象文字列
const DIR_NAME: &str = "[DIR_NAME]";

// メッセージフォーマットのファイル名置換対象文字列
const FILE_NAME: &str = "[FILE_NAME]";

// デフォルトのメッセージフォーマット
const DEFAULT_MESSAGE_FORMAT: &str = concatcp!(DIR_NAME, "\n", FILE_NAME);

// デフォルトの設定値ファイルが書かれたパス
const DEFAULT_CONFIG: &str = include_str!("../config/default_config.json");

// メッセージフォーマットファイル名
const MESSAGE_PATH: &str = "message.txt";

// 設定ファイル名
const CONFIG_PATH: &str = "config.json";

/// 通知の上に書かれるアプリケーションタイトル
const APP_TITLE: &str = "パスをコピー";

/// 通知センターで使うアプリケーションID
const APP_ID: &str = "win-path-copy";

/// 文字列のうち特定の文字列をフォルダ名とファイル名に置換する
/// # Arguments
/// -   ``directory_name``:フォルダパス
/// -   ``file_name``:ファイル名
/// -   ``format``:置換元文字列
/// # Return
/// -   置換後の文字列
fn place_text(directory_name:&str,file_name:&str,format:&str) -> String{
    format.replace(DIR_NAME,directory_name).replace(FILE_NAME,file_name)
}

/// 文字列をクリップボードに詰める
/// # Arguments
/// -   ``text``:文字列
/// # Panic
/// -   以下の場合Errを返す
///     -   クリップボードへのプッシュに失敗した場合
fn copy_text(text: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut clipboard = Clipboard::new()?;
    clipboard.set_text(text)?;
    Ok(())
}

/// 文字列をWindowsの通知センターに送る
/// # Arguments
/// -   ``message``:文字列
/// # Panic
/// -   以下の場合Errを返す
///     -   通知センターの通知オブジェクト作成に失敗した場合
fn notice(message: &str) -> Result<(), Box<dyn std::error::Error>> {
    let notifier = Notifier::builder(APP_ID,APP_TITLE).register()?;
    notifier.show(&Toast::new(APP_TITLE).body(message))?;
    Ok(())
}

/// JSON形式の文字列からConfig値を抜き出す
/// # Arguments
/// -   ``buffer``:文字列
/// # Panic
/// -   以下の場合Errを返す
///     -   JSON形式ではない文字列だった場合
///     -   ``CONFIG_KEYS``にあるキーが存在しない場合
fn parse_config(buffer:&str)->Result<Config,Box<dyn std::error::Error>>{
    let entries:HashMap<String, serde_json::Value> = serde_json::from_str(buffer)?;
    let separator = entries[CONFIG_KEYS.separator].as_str().ok_or(std::io::Error::from(std::io::ErrorKind::InvalidData))?;
    let is_available_notification = entries[CONFIG_KEYS.is_available_notification].as_bool().ok_or(std::io::Error::from(std::io::ErrorKind::InvalidData))?;
    Ok(Config {
        separator : separator.to_string(),
        is_available_notification : is_available_notification,
    })
}

/// configファイルを読み込む
/// 何らかの設定値が不正値の場合はデフォルト設定値を返す
/// # Return
/// -   読み込んだ設定値
/// # Panic
/// -   以下の場合Errを返す
///     -   プログラムの実行パスが取得できなかったとき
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

/// メッセージフォーマットファイルを読み込む
/// 何らかの設定値が不正値の場合はデフォルト設定値を返す
/// # Return
/// -   読み込んだ設定値
/// # Panic
/// -   以下の場合Errを返す
///     -   プログラムの実行パスが取得できなかったとき
fn fetch_message_format()->Result<String,std::io::Error>{
    let current_path = env::current_exe()?;
    let current_dir = current_path.parent().unwrap();
    let message_path = current_dir.join(MESSAGE_PATH);
    Ok(match fs::read_to_string(message_path){
        Ok(ret_val) => ret_val,
        Err(_)=>DEFAULT_MESSAGE_FORMAT.to_string()
    })
}

/// 引数パスを取得する
/// # Return
/// -   フォルダ名とファイル名を切り出した引数パス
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
    let mut completed_text = place_text(&file_path.directory_name.to_string(),&file_path.file_name.to_string(),&message_format);
    completed_text = completed_text.replace("\\", &config.separator);
    
    //Windows通知呼び出し
    if config.is_available_notification{
        notice(&completed_text)?
    }

    //クリップボードへのコピー
    copy_text(&completed_text)?;
    Ok(())
}


