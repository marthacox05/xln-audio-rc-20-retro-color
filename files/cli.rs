//! Minimal command-line interface for the Xln Audio Rc 20 Retro Color helper binary.

use std::env;

pub enum Command {
    Version,
    Help,
    Install,
    Repair,
    Uninstall,
    Unknown(String),
}

pub fn parse() -> Command {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()).unwrap_or("") {
        "--version" | "-v" => Command::Version,
        "--help"    | "-h" => Command::Help,
        "install"          => Command::Install,
        "repair"           => Command::Repair,
        "uninstall"        => Command::Uninstall,
        other              => Command::Unknown(other.to_string()),
    }
}

pub fn help_text() -> &'static str {
    "Xln Audio Rc 20 Retro Color v4.3.17 - Windows helper\n\
     \n\
     USAGE:\n\
         xln-audio-rc-20-retro-color-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Xln Audio Rc 20 Retro Color\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Xln Audio Rc 20 Retro Color and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
