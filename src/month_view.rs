//! Turns a month of the BS calendar into what the UI draws

use std::error::Error;

use chrono::Weekday;
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::calendar::{BsDate, ViewKind, build_grid};
use crate::format::{ad_label, numerals};
use crate::{AppWindow, Day, Settings};

pub fn show(ui: &AppWindow, anchor: BsDate, today: BsDate) -> Result<(), Box<dyn Error>> {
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

    // AD months covered by this BS month, e.g. "Dec 2026 - Jan 2027"
    let mut in_month = grid.weeks.iter().flatten().filter(|c| c.in_focus);
    let first = in_month.next().expect("a month has days").ad;
    let last = in_month.next_back().expect("a month has days").ad;
    let span = format!("{} - {}", first.format("%b %Y"), last.format("%b %Y"));
    ui.set_ad_span(span.into());

    let year = numerals(anchor.year(), devanagari);
    ui.set_heading(format!("{} {year}", grid.anchor_month).into());
    ui.set_days(ModelRc::new(VecModel::from(days)));
    Ok(())
}
