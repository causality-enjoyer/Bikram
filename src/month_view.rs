//! Turns a month of the BS calendar into what the UI draws

use std::error::Error;

use chrono::Weekday;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::calendar::{BsDate, Confidence, Grid, ViewKind, build_grid};
use crate::config::Config;
use crate::format::{ad_label, numerals};
use crate::{AppWindow, Day, Settings};

fn month_grid(anchor: BsDate, today: BsDate, week_start: Weekday) -> Result<Grid, Box<dyn Error>> {
    Ok(build_grid(anchor, ViewKind::Month, week_start, today)?)
}

/// the date in the cell;
/// none outside the table
pub fn date_at(anchor: BsDate, today: BsDate, config: &Config, index: usize) -> Option<BsDate> {
    let grid = month_grid(anchor, today, config.week_start).ok()?;
    grid.weeks.iter().flatten().nth(index)?.bs
}

fn weekday_names(week_start: Weekday, devanagari: bool) -> Vec<SharedString> {
    let mut names = if devanagari {
        ["सोम", "मंग", "बुध", "बिही", "शुक्र", "शनि", "आइत"]
    } else {
        ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
    };
    names.rotate_left(week_start.num_days_from_monday() as usize);
    names.into_iter().map(SharedString::from).collect()
}

/// `anchor` is the selected day; its month is the one being shown;
/// header names, rotated to begin on `week_start`
pub fn show(
    ui: &AppWindow,
    anchor: BsDate,
    today: BsDate,
    config: &Config,
) -> Result<(), Box<dyn Error>> {
    let devanagari = ui.global::<Settings>().get_devanagari();
    let grid = month_grid(anchor, today, config.week_start)?;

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
            is_weekend: config.weekend.contains(&cell.weekday),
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
    let names = weekday_names(config.week_start, devanagari);
    ui.set_weekdays(ModelRc::new(VecModel::from(names)));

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
