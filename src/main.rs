mod app;
mod dictionary;
mod event;
mod readout;
#[cfg(test)]
mod tests;
mod theme;
mod ui;

use dictionary::{Dictionary, normalize};
use std::{
    io::{self, IsTerminal},
    path::PathBuf,
    process::ExitCode,
};

const USAGE: &str = "usage: dic [-h] [-p WORD] [--brief]";
const HELP: &str = r#"离线英汉词典，直接运行进入交互界面。

options:
  -h, --help        show this help message and exit
  -p, --print WORD  打印中文释义和双语例句，短语请加引号，如 dic -p "look up"
  --brief           与 -p 一起使用，仅打印释义"#;

enum Command {
    Help,
    Interactive,
    Print { word: String, brief: bool },
}

fn parse_args() -> Result<Command, String> {
    let mut args = std::env::args().skip(1);
    let mut query = None;
    let mut brief = false;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => return Ok(Command::Help),
            "--brief" => brief = true,
            "-p" | "--print" => {
                query = Some(
                    args.next()
                        .filter(|s| !s.starts_with('-') || s == "-" || s.parse::<f64>().is_ok())
                        .ok_or("argument -p/--print: expected one argument")?,
                );
            }
            _ if arg.starts_with("--print=") => query = Some(arg[8..].to_owned()),
            _ if arg.starts_with("-p") => {
                query = Some(arg[2..].strip_prefix('=').unwrap_or(&arg[2..]).to_owned())
            }
            _ => return Err(format!("unrecognized arguments: {arg}")),
        }
    }
    if let Some(q) = query {
        let word = normalize(&q);
        if word.is_empty() {
            return Err("请输入英文单词或短语".into());
        }
        return Ok(Command::Print { word, brief });
    }
    if brief {
        return Err("--brief 需要与 -p 一起使用".into());
    }
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err("交互界面需要终端，请使用 dic -p WORD".into());
    }
    Ok(Command::Interactive)
}

fn dictionary_path() -> PathBuf {
    if let Some(path) = std::env::var_os("HORIZON_DB").filter(|s| !s.is_empty()) {
        return path.into();
    }
    // Follow Homebrew's symlink so the executable and database use the same version.
    if let Ok(exe) = std::env::current_exe().and_then(|path| path.canonicalize())
        && exe.ends_with("bin/dic")
        && let Some(prefix) = exe.parent().and_then(|bin| bin.parent())
    {
        return prefix.join("share/dic/ecdict.sqlite3");
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data/ecdict.sqlite3")
}

fn run() -> Result<ExitCode, String> {
    let command = parse_args().map_err(|msg| format!("{USAGE}\ndic: error: {msg}"))?;
    if matches!(command, Command::Help) {
        println!("{USAGE}\n\n{HELP}");
        return Ok(ExitCode::SUCCESS);
    }
    let path = dictionary_path();
    let error = |e| {
        format!(
            "无法读取本地词库 {}（{e}）。请检查 HORIZON_DB 或词库文件。",
            path.display()
        )
    };
    let db = Dictionary::open(&path).map_err(error)?;
    if let Command::Print { word, brief } = command {
        let entry = match db.lookup(&word) {
            Ok(entry) => entry,
            Err(rusqlite::Error::QueryReturnedNoRows) => {
                eprintln!("未找到词条「{word}」");
                return Ok(ExitCode::FAILURE);
            }
            Err(e) => return Err(error(e)),
        };
        println!("{}", entry.meaning);
        if !brief && !entry.examples.is_empty() {
            println!("\n例句");
            for (i, (en, zh)) in entry.examples.iter().enumerate() {
                println!("{}. {en}\n   {zh}", i + 1);
            }
        }
    } else {
        let mut app = app::App::new(db);
        // Ratatui installs a panic hook before enabling raw mode.
        let mut terminal = ratatui::init();
        let result = event::run(&mut terminal, &mut app);
        ratatui::restore();
        result.map_err(|e| format!("终端显示失败，{e}"))?;
    }
    Ok(ExitCode::SUCCESS)
}

fn main() -> ExitCode {
    run().unwrap_or_else(|e| {
        eprintln!("{e}");
        ExitCode::from(2)
    })
}
