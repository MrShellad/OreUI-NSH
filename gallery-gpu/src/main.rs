//! GPU-Native Windows Desktop Gallery for `nsh-oreui`.
//!
//! Compiles `../gallery/App.tsx` with `nsh-oreui` + `nsh-base` and renders it
//! directly inside a hardware-accelerated Win32 + Direct2D + DirectWrite window
//! via NSH's official `nsh-platform-windows` backend.

use std::{
    path::{Path, PathBuf},
    process::ExitCode,
};

use nsh_core::prelude::Appearance;
use nsh_platform_windows::{AppOptions, AppSource, Limits, run_app, set_ui_sets};

const OFFICIAL_COUNTER: &str =
    r"C:\Users\fakba\.cargo\git\checkouts\nsh-9218b667fc8c8325\02c8f4f\examples\counter\App.tsx";

struct ConsoleLogger;

impl log::Log for ConsoleLogger {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        metadata.level() <= log::Level::Info
    }

    fn log(&self, record: &log::Record<'_>) {
        if self.enabled(record.metadata()) {
            eprintln!("[{} {}] {}", record.level(), record.target(), record.args());
        }
    }

    fn flush(&self) {}
}

static LOGGER: ConsoleLogger = ConsoleLogger;

fn main() -> ExitCode {
    let _ = log::set_logger(&LOGGER);
    log::set_max_level(log::LevelFilter::Info);

    let use_counter = std::env::args().any(|a| a == "--counter")
        || std::env::var("GALLERY_COUNTER").is_ok_and(|v| v == "1");

    let sets = vec![nsh_base::registry(), nsh_oreui::registry()];
    let entry: PathBuf = if use_counter {
        PathBuf::from(OFFICIAL_COUNTER)
    } else {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../gallery/App.tsx")
    };
    eprintln!("[gallery-windows] Compiling {} ...", entry.display());

    let bundle = match nsh_testing::compile_tsx(&entry, &sets) {
        Ok(b) => b,
        Err(err) => {
            eprintln!("[gallery-windows] Failed to compile {}: {err:?}", entry.display());
            return ExitCode::FAILURE;
        }
    };

    eprintln!(
        "[gallery-windows] Bundle compiled successfully. Launching Win32 + Direct2D window..."
    );
    set_ui_sets(vec![nsh_base::registry(), nsh_oreui::registry()]);

    let options = AppOptions {
        app_id: if use_counter {
            "dev.oreui.nsh.counter.probe".into()
        } else {
            "dev.oreui.nsh.gallery.windows".into()
        },
        title: if use_counter {
            "NSH Official Counter Probe".into()
        } else {
            "OreUI-NSH Windows Native Gallery".into()
        },
        size: (1160, 780),
        appearance: if use_counter {
            Appearance::Light
        } else {
            Appearance::Dark
        },
        limits: Limits::standalone(),
        ..AppOptions::default()
    };

    run_app(AppSource::Bundle(bundle), options)
}
