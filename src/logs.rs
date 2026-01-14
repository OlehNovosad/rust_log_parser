use chrono::Local;
use std::fs::OpenOptions;
use std::io::Write;

const LOG_PATH: &str = "logs/logs.log";

pub fn log_msg(level: &str, msg: &str) -> std::io::Result<()> {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(crate::logs::LOG_PATH)?;
    let ts = Local::now().format("%Y-%m-%d %H:%M:%S");

    let log = format!("[{}] [{}] {}", ts, level, msg);
    writeln!(file, "{}", log).expect("Unable to write!");

    Ok(())
}

#[macro_export]
macro_rules! log_info {
    ($($msg:tt)*) => {
        crate::logs::log_msg("INFO", &format!($($msg)*)).expect("Unable to log!");
    };
}

#[macro_export]
macro_rules! log_debug {
    ($($msg:tt)*) => {
        crate::logs::log_msg("DEBUG", &format!($($msg)*)).expect("Unable to log!");
    };
}

#[macro_export]
macro_rules! log_err {
    ($($msg:tt)*) => {
        crate::logs::log_msg("ERROR", &format!($($msg)*)).expect("Unable to log!");
    };
}
