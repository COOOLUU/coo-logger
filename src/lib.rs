use tracing_subscriber::{fmt, prelude::*, EnvFilter};
use tracing_appender::non_blocking;

pub struct LoggerGuard {
    _fmt_guard: non_blocking::WorkerGuard,
    _file_guard: non_blocking::WorkerGuard,
}

pub fn init_logger(log_dir: &str, log_prefix: &str) -> LoggerGuard {
    let file_appender = tracing_appender::rolling::daily(log_dir, log_prefix);
    let (non_blocking_file, file_guard) = tracing_appender::non_blocking(file_appender);
    
    let (non_blocking_stdout, fmt_guard) = tracing_appender::non_blocking(std::io::stdout());

    let subscriber = tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .with(fmt::layer().with_writer(non_blocking_stdout).with_target(false))
        .with(fmt::layer().json().with_writer(non_blocking_file));

    tracing::subscriber::set_global_default(subscriber).expect("Failed to set logger");

    LoggerGuard {
        _fmt_guard: fmt_guard,
        _file_guard: file_guard,
    }
}
