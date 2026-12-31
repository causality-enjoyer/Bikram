//! Turns a month of the BS calendar into what the UI draws

use std::error::Error;

use chrono::Weekday;
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::calendar::{BsDate, Confidence, Grid, ViewKind, build_grid};
use crate::format::{ad_label, numerals};
use crate::{AppWindow, Day, Settings};

fn month_grid(anchor: BsDate, today: BsDate) -> Result<Grid, Box<dyn Error>> {
    Ok(build_grid(anchor, ViewKind::Month, Weekday::Mon, today)?)
}

/// the date in the cell;
/// none outside the table
pub fn date_at(anchor: BsDate, today: BsDate, index: usize) -> Option<BsDate> {
    let grid = month_grid(anchor, today).ok()?;
    grid.weeks.iter().flatten().nth(index)?.bs
}

pub fn show(ui: &AppWindow, anchor: BsDate, today: BsDate) -> Result<(), Box<dyn Error>> {
    let devanagari = ui.global::<Settings>().get_devanagari();
    let grid = month_grid(anchor, today)?;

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
            is_selected: cell.bs == Some(anchor),
            is_weekend: matches!(cell.weekday, Weekday::Sat | Weekday::Sun),
            in_focus: cell.in_focus,
        })
        .collect();

    // AD months covered by this BS month, e.g. "Dec 2026 - Jan 2027"
    let mut in_month = grid.weeks.iter().flatten().filter(|c| c.in_focus);
    let first = in_month.next().expect("a month has days").ad;
    let last = in_month.next_back().expect("a month has days").ad;
    let span = format!("{} - {}", first.format("%b %Y"), last.format("%b %Y"));
    ui.set_ad_span(span.into());

    let year = numerals(anchor.year(), devanagari);
    ui.set_heading(format!("{} {year}", grid.anchor_month).into());
    ui.set_days(ModelRc::new(VecModel::from(days)));

    // status line for the selected day
    let day = numerals(anchor.day(), devanagari);
    let date = format!("{}, {day} {} {year}", anchor.weekday(), anchor.month_name());
    ui.set_status_date(date.into());
    let mut ad = anchor.to_ad().format("%-d %b %Y").to_string();
    if anchor.confidence() == Confidence::Provisional {
        ad = format!("provisional · {ad}");
    }
    ui.set_status_ad(ad.into());
    // any redraw clears the last message
    ui.set_status_message("".into());

    Ok(())
}
