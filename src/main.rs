// Prevent console window in addition to Slint window in Windows release builds when, e.g., starting the app via file manager. Ignored on other platforms.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::error::Error;

slint::include_modules!();

// we'll see how much code we'll import and actually use if, so
// allowing these for a while
#[allow(dead_code, unused_imports)]
mod calendar;
mod config;
mod controller;
mod format;
mod month_view;

fn main() -> Result<(), Box<dyn Error>> {
    let ui = AppWindow::new()?;
    let _timer = controller::connect(&ui)?; // must live as long as the window lives
    ui.run()?;
    Ok(())
}
