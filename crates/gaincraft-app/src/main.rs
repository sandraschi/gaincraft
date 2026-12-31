#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! `gaincraft-app`: Standalone binary entrypoint.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

fn main() -> std::process::ExitCode {
    craft_biz_ui::app::main_with(
        gaincraft_app::default_db(),
        gaincraft_app::open,
        "gain_demo_seed",
    )
}
