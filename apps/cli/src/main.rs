//! Headless CLI binary for servers (no GUI / X11 / Wayland dependencies).

use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    dowel::i18n::from_env();
    while let Some(i) = args.iter().position(|a| a == "--lang" || a.starts_with("--lang=")) {
        let (lang, n) = match args[i].strip_prefix("--lang=") {
            Some(l) => (l.to_string(), 1),
            None => (args.get(i + 1).filter(|l| !l.starts_with('-')).cloned().unwrap_or_default(), 2),
        };
        dowel::i18n::set_language(&lang);
        args.drain(i..(i + n).min(args.len()));
    }
    if matches!(args.first().map(String::as_str), Some("--version" | "-V")) {
        println!("dowel-craft-cli {}+zerno.pr3-pr4", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    dowel_craft_cli::main(&args)
}
