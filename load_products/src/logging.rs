use std::fmt;

use chrono::Local;
use nu_ansi_term::{Color, Style};
use tracing::{
    Event, Level, Subscriber,
    field::{Field, Visit},
};
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::{
    EnvFilter,
    fmt::{FmtContext, FormatEvent, FormatFields, format::Writer},
    layer::SubscriberExt,
    registry::LookupSpan,
    util::SubscriberInitExt,
};
const TIMESTAMP_FORMAT: &str = "%d-%m-%Y %H:%M:%S";
const DEFAULT_FILTER: &str = "info";
const DEFAULT_LOG_FILE: &str = "load_products.log";

/// Formatter unificado para terminal (com cores ANSI) e arquivo (texto puro).
#[derive(Debug, Clone, Copy)]
pub struct CliFormatter {
    ansi: bool,
    show_target: bool,
}

impl CliFormatter {
    #[inline]
    pub const fn new(ansi: bool, show_target: bool) -> Self {
        Self { ansi, show_target }
    }
}

impl<S, N> FormatEvent<S, N> for CliFormatter
where
    S: Subscriber + for<'a> LookupSpan<'a>,
    N: for<'a> FormatFields<'a> + 'static,
{
    fn format_event(
        &self,
        ctx: &FmtContext<'_, S, N>,
        mut writer: Writer<'_>,
        event: &Event<'_>,
    ) -> fmt::Result {
        let meta = event.metadata();
        let now = Local::now().format(TIMESTAMP_FORMAT);
        let level = *meta.level();

        if self.ansi {
            let dim = Style::new().dimmed();
            let pipe = dim.paint("│");
            let (badge_style, level_str) = level_appearance(level);

            // 1. Timestamp
            write!(
                writer,
                "{}{}{} {} ",
                dim.prefix(),
                now,
                dim.suffix(),
                pipe
            )?;

            // 2. Level (Alinhado em 5 colunas)
            write!(writer, "{} {} ", badge_style.paint(level_str), pipe)?;

            // 3. Contexto de Spans (se houver spans ativos)
            if let Some(scope) = ctx.event_scope() {
                let mut seen = false;
                for span in scope.from_root() {
                    write!(writer, "{}", Color::Purple.bold().paint(span.name()))?;
                    seen = true;

                    let ext = span.extensions();
                    if let Some(fields) = ext.get::<tracing_subscriber::fmt::FormattedFields<N>>()
                        && !fields.is_empty()
                    {
                        write!(
                            writer,
                            "{}{}{}{}",
                            dim.paint("{"),
                            fields.as_str(),
                            dim.paint("}"),
                            dim.paint(":")
                        )?;
                    } else {
                        write!(writer, "{}", dim.paint(":"))?;
                    }
                }
                if seen {
                    write!(writer, " ")?;
                }
            }

            // 4. Target (Módulo de origem)
            if self.show_target {
                write!(
                    writer,
                    "{} ",
                    Color::Fixed(244).paint(format!("[{}]", meta.target()))
                )?;
            }

            // 5. Mensagem e campos estruturados (key=value)
            let mut visitor = FieldVisitor::new(writer.by_ref(), true, level);
            event.record(&mut visitor);
            visitor.finish()?;
        } else {
            let (_, level_str) = level_appearance(level);

            // Formato limpo e alinhado para arquivos de log (sem códigos ANSI)
            write!(writer, "{now} | {level_str} | ")?;

            if let Some(scope) = ctx.event_scope() {
                let mut seen = false;
                for span in scope.from_root() {
                    write!(writer, "{}", span.name())?;
                    seen = true;

                    let ext = span.extensions();
                    if let Some(fields) = ext.get::<tracing_subscriber::fmt::FormattedFields<N>>()
                        && !fields.is_empty()
                    {
                        write!(writer, "{{{}}}:", fields.as_str())?;
                    } else {
                        write!(writer, ":")?;
                    }
                }
                if seen {
                    write!(writer, " ")?;
                }
            }

            if self.show_target {
                write!(writer, "[{}] ", meta.target())?;
            }

            let mut visitor = FieldVisitor::new(writer.by_ref(), false, level);
            event.record(&mut visitor);
            visitor.finish()?;
        }

        writeln!(writer)
    }
}

/// Retorna o estilo ANSI e a string de largura fixa (5 caracteres) para cada nível.
#[inline]
fn level_appearance(level: Level) -> (Style, &'static str) {
    match level {
        Level::ERROR => (Color::Red.bold(), "ERROR"),
        Level::WARN => (Color::Yellow.bold(), "WARN "),
        Level::INFO => (Color::Green.bold(), "INFO "),
        Level::DEBUG => (Color::Blue.bold(), "DEBUG"),
        Level::TRACE => (Color::Purple.bold(), "TRACE"),
    }
}

/// Visitor zero-allocation para separar a mensagem principal dos campos `key=value`.
struct FieldVisitor<'a> {
    writer: Writer<'a>,
    ansi: bool,
    level: Level,
    has_written_message: bool,
    result: fmt::Result,
}

impl<'a> FieldVisitor<'a> {
    #[inline]
    fn new(writer: Writer<'a>, ansi: bool, level: Level) -> Self {
        Self {
            writer,
            ansi,
            level,
            has_written_message: false,
            result: Ok(()),
        }
    }

    #[inline]
    fn finish(self) -> fmt::Result {
        self.result
    }

    #[inline]
    fn message_style(&self) -> Style {
        match self.level {
            Level::ERROR => Color::Red.normal(),
            Level::WARN => Color::Yellow.normal(),
            _ => Color::Cyan.normal(),
        }
    }
}

impl Visit for FieldVisitor<'_> {
    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        if self.result.is_err() {
            return;
        }

        if field.name() == "message" {
            if self.ansi {
                let style = self.message_style();
                self.result = write!(
                    self.writer,
                    "{}{:?}{}",
                    style.prefix(),
                    value,
                    style.suffix()
                );
            } else {
                self.result = write!(self.writer, "{:?}", value);
            }
            self.has_written_message = true;
        } else {
            let prefix = if self.has_written_message { " " } else { "" };
            if self.ansi {
                let key_style = Style::new().dimmed().italic();
                let eq_style = Style::new().dimmed();
                let val_style = Color::White.bold();

                self.result = write!(
                    self.writer,
                    "{prefix}{}{}{}{}{}{:?}{}",
                    key_style.prefix(),
                    field.name(),
                    key_style.suffix(),
                    eq_style.paint("="),
                    val_style.prefix(),
                    value,
                    val_style.suffix(),
                );
            } else {
                self.result = write!(self.writer, "{prefix}{}={:?}", field.name(), value);
            }
            self.has_written_message = true;
        }
    }

    fn record_str(&mut self, field: &Field, value: &str) {
        if self.result.is_err() {
            return;
        }

        if field.name() == "message" {
            if self.ansi {
                let style = self.message_style();
                self.result = write!(
                    self.writer,
                    "{}{}{}",
                    style.prefix(),
                    value,
                    style.suffix()
                );
            } else {
                self.result = write!(self.writer, "{value}");
            }
            self.has_written_message = true;
        } else {
            self.record_debug(field, &value);
        }
    }
}

/// Inicializa o sistema de logs padrão do projeto.
/// Mantém compatibilidade direta com `let _log_guard = logging::init();`.
pub fn init() -> WorkerGuard {
    init_with(DEFAULT_LOG_FILE, DEFAULT_FILTER, false)
}

/// Inicialização parametrizada para reutilização rápida em qualquer CLI.
pub fn init_with(log_file_name: &str, default_filter: &str, show_target: bool) -> WorkerGuard {
    let env_filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default_filter));

    let file_appender = tracing_appender::rolling::never(".", log_file_name);
    let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);

    let stdout_layer = tracing_subscriber::fmt::layer()
        .with_ansi(true)
        .event_format(CliFormatter::new(true, show_target));

    let file_layer = tracing_subscriber::fmt::layer()
        .with_ansi(false)
        .with_writer(non_blocking)
        .event_format(CliFormatter::new(false, show_target));

    tracing_subscriber::registry()
        .with(env_filter)
        .with(stdout_layer)
        .with(file_layer)
        .init();

    guard
}
