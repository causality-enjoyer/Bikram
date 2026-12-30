// Prevent console window in addition to Slint window in Windows release builds when, e.g., starting the app via file manager. Ignored on other platforms.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::cell::Cell;
use std::error::Error;
use std::rc::Rc;
use std::time::Duration;

use chrono::{Datelike, NaiveDate, Weekday};
use slint::{ModelRc, Timer, TimerMode, VecModel};

slint::include_modules!();

// we'll see how much code we'll import and actually use if, so
// allowing these for a while
#[allow(dead_code, unused_imports)]
mod calendar;

use calendar::{BsDate, ViewKind, build_grid};

fn show_month(ui: &AppWindow, anchor: BsDate, today: BsDate) -> Result<(), Box<dyn Error>> {
    let devanagari = ui.global::<Settings>().get_devanagari();
    let grid = build_grid(anchor, ViewKind::Month, Weekday::Mon, today)?;

    let days: Vec<Day> = grid
        .weeks
        .iter()
        .flatten()
        .map(|cell| Day {
            day: cell
                .bs
                .map_or(String::new(), |date| numerals(date.day(), devanagari))
                .into(),
            ad: ad_label(cell.ad).into(),
            is_today: cell.is_today,
            is_weekend: matches!(cell.weekday, Weekday::Sat | Weekday::Sun),
            in_focus: cell.in_focus,
        })
        .collect();

    // AD months covered by this BS month, e.g., "Dec 2026 - Jan 2027"
    let mut in_month = grid.weeks.iter().flatten().filter(|c| c.in_focus);
    let first = in_month.next().expect("a month has days").ad;
    let last = in_month.next_back().expect("a month has days").ad;
    let spaan = format!("{} - {}", first.format("%b %Y"), last.format("%b %Y"));
    ui.set_ad_span(spaan.into());

    let year = numerals(anchor.year(), devanagari);
    ui.set_heading(format!("{} {year}", grid.anchor_month).into());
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
    let today = Rc::new(Cell::new(today));
    let anchor = Rc::new(Cell::new(today.get()));
    show_month(&ui, anchor.get(), today.get())?;

    let ui_handle = ui.as_weak();
    let (shown, now) = (anchor.clone(), today.clone());
    ui.on_request_month(move |offset| {
        let ui = ui_handle.unwrap();
        // fails only past the ends of the table: stay where we are
        if let Ok(next) = shown.get().add_months(offset) {
            shown.set(next);
            show_month(&ui, next, now.get()).expect("a valid date");
        }
    });

    let ui_handle = ui.as_weak();
    let (shown, now) = (anchor.clone(), today.clone());
    ui.on_request_today(move || {
        let ui = ui_handle.unwrap();
        shown.set(now.get());
        show_month(&ui, now.get(), now.get()).expect("a valid date");
    });

    let ui_handle = ui.as_weak();
    let (shown, now) = (anchor.clone(), today.clone());
    ui.on_refresh(move || {
        let ui = ui_handle.unwrap();
        show_month(&ui, shown.get(), now.get()).expect("a valid date");
    });

    // check for a new day; the timer stops if `timer` is dropped
    let ui_handle = ui.as_weak();
    let timer = Timer::default();
    timer.start(TimerMode::Repeated, Duration::from_secs(30), move || {
        let Ok(new_today) = BsDate::today() else {
            return;
        };

        let old_today = today.replace(new_today);
        if old_today == new_today {
            return;
        }
        // if we were looking at the current month, follow it into the next
        if anchor.get().first_of_month() == old_today.first_of_month() {
            anchor.set(new_today);
        }
        let ui = ui_handle.unwrap();
        show_month(&ui, anchor.get(), new_today).expect("a valid date");
    });

    ui.run()?;
    Ok(())
}

/// Write a number in latin or devanagari digits
fn numerals(n: impl ToString, devanagari: bool) -> String {
    let text = n.to_string();
    if !devanagari {
        return text;
    }
    text.chars()
        .map(|c| match c.to_digit(10) {
            // the devanagari digits start at U+0966 and ar consecutive
            Some(d) => char::from_u32(0x0966 + d).expect("a Devanagari digit"),
            None => c,
        })
        .collect()
}
