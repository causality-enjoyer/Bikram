// Prevent console window in addition to Slint window in Windows release builds when, e.g., starting the app via file manager. Ignored on other platforms.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::cell::Cell;
use std::error::Error;
use std::rc::Rc;

use chrono::{Datelike, NaiveDate, Weekday};
use slint::{ModelRc, VecModel};

slint::include_modules!();

// we'll see how much code we'll import and actually use if, so
// allowing these for a while
#[allow(dead_code, unused_imports)]
mod calendar;

use calendar::{BsDate, ViewKind, build_grid};

fn show_month(ui: &AppWindow, anchor: BsDate, today: BsDate) -> Result<(), Box<dyn Error>> {
    let grid = build_grid(anchor, ViewKind::Month, Weekday::Mon, today)?;

    let days: Vec<Day> = grid
        .weeks
        .iter()
        .flatten()
        .map(|cell| Day {
            day: cell.bs.map_or(0, |date| date.day().into()),
            ad: ad_label(cell.ad).into(),
            is_today: cell.is_today,
            is_weekend: matches!(cell.weekday, Weekday::Sat | Weekday::Sun),
            in_focus: cell.in_focus,
        })
        .collect();

    ui.set_heading(format!("{} {}", grid.anchor_month, anchor.year()).into());
    ui.set_days(ModelRc::new(VecModel::from(days)));
    Ok(())
}

fn ad_label(date: NaiveDate) -> String {
    if date.day() == 1 {
        date.format("%-d %b").to_string() // "1 Jan"
    } else {
        date.day().to_string() // "2"
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let ui = AppWindow::new()?;

    let today = BsDate::today()?;
    // the month on screen, shared by both callbacks
    let anchor = Rc::new(Cell::new(today));
    show_month(&ui, today, today)?;

    let ui_handle = ui.as_weak();
    let shown = anchor.clone();
    ui.on_request_month(move |offset| {
        let ui = ui_handle.unwrap();
        // fails only past the ends of the table: stay where we are
        if let Ok(next) = shown.get().add_months(offset) {
            shown.set(next);
            show_month(&ui, next, today).expect("a valid date");
        }
    });

    let ui_handle = ui.as_weak();
    ui.on_request_today(move || {
        let ui = ui_handle.unwrap();
        anchor.set(today);
        show_month(&ui, today, today).expect("a valid date");
    });

    ui.run()?;
    Ok(())
}
