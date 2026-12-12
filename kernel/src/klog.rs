//! Kernel logging (`klog!`) with severity levels and subsystem tags.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogLevel {
    Error,
    Warn,
    Info,
    Debug,
    Trace,
}

impl LogLevel {
    pub const fn as_tag(self) -> &'static str {
        match self {
            Self::Error => "ERROR",
            Self::Warn => "WARN ",
            Self::Info => "INFO ",
            Self::Debug => "DEBUG",
            Self::Trace => "TRACE",
        }
    }
}

pub fn log_impl(level: LogLevel, subsystem: &str, args: core::fmt::Arguments<'_>) {
    crate::serial::write_fmt(format_args!(
        "[{}][{}] {}\n",
        level.as_tag(),
        subsystem,
        args
    ));
}

#[macro_export]
macro_rules! klog {
    ($level:expr, $subsys:expr, $($arg:tt)*) => {
        $crate::klog::log_impl($level, $subsys, format_args!($($arg)*))
    };
}

#[macro_export]
macro_rules! kprintln {
    ($($arg:tt)*) => {
        $crate::serial::write_fmt(format_args!("{}\n", format_args!($($arg)*)))
    };
}
