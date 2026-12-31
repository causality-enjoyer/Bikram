//! App state
//!
use std::cell::Cell;
use std::error::Error;
use std::rc::Rc;
use std::time::Duration;

use slint::{ComponentHandle, Timer, TimerMode};

use crate::calendar::BsDate;
use crate::config::{self, Config, ThemeChoice};
use crate::month_view;
use crate::{AppWindow, Settings, Theme};

/// Shown when a move would leave the table
const RANGE_END: &str = "end of calendar range";

struct State {
    /// as loaded; only the week start and weekends are read after startup
    config: Config,
    today: Cell<BsDate>,
    /// any daate in the month on screen
    anchor: Cell<BsDate>,
}

impl State {
    fn render(&self, ui: &AppWindow) {
        let (anchor, today) = (self.anchor.get(), self.today.get());
        month_view::show(ui, anchor, today, &self.config).expect("a valid date");
    }

    /// false past the ends of the table;
    /// we stay where we are
    fn move_days(&self, offset: i32) -> bool {
        let next = self.anchor.get().add_days(offset.into());
        if let Ok(date) = next {
            self.anchor.set(date);
        }
        next.is_ok()
    }

    /// false past the ends of the table;
    /// we stay where we are
    fn move_months(&self, offset: i32) -> bool {
        let next = self.anchor.get().add_months(offset);
        if let Ok(date) = next {
            self.anchor.set(date);
        }
        next.is_ok()
    }

    fn select_cell(&self, index: i32) {
        let Ok(index) = usize::try_from(index) else {
            return;
        };
        if let Some(date) =
            month_view::date_at(self.anchor.get(), self.today.get(), &self.config, index)
        {
            self.anchor.set(date);
        }
    }

    fn go_today(&self) {
        self.anchor.set(self.today.get());
    }

    fn set_today(&self, new_today: BsDate) -> bool {
        let old_today = self.today.replace(new_today);
        // follow into the new day only if today was selected
        if self.anchor.get() == old_today {
            self.anchor.set(new_today);
        }
        old_today != new_today
    }
}

/// Puts the saved settings into the UI
fn apply(ui: &AppWindow, config: &Config) {
    let settings = ui.global::<Settings>();
    settings.set_vim(config.vim);
    settings.set_devanagari(config.devanagari);
    // system keeps the binding in theme.slint
    match config.theme {
        ThemeChoice::System => {}
        ThemeChoice::Light => ui.global::<Theme>().set_dark(false),
        ThemeChoice::Dark => ui.global::<Theme>().set_dark(true),
    }
}

/// shows a failed save in the status line
fn report(ui: &AppWindow, saved: Result<(), Box<dyn Error>>) {
    if let Err(e) = saved {
        eprintln!("config.json: {e}");
        ui.set_status_message("couldn't save config.json".into());
    }
}

/// Draws the first month and hooks up the callbacks;
/// the returned timer stops if it is dropped
pub fn connect(ui: &AppWindow) -> Result<Timer, Box<dyn Error>> {
    let today = BsDate::today()?;
    let (config, warning) = config::load();
    apply(ui, &config);
    let state = Rc::new(State {
        config,
        today: Cell::new(today),
        anchor: Cell::new(today),
    });
    state.render(ui);
    if let Some(warning) = warning {
        ui.set_status_message(warning.into());
    }

    let weak = ui.as_weak();
    ui.on_save_numerals(move || {
        let ui = weak.unwrap();
        let numerals = if ui.global::<Settings>().get_devanagari() {
            "devanagari"
        } else {
            "latin"
        };
        report(&ui, config::save("numerals", numerals));
    });

    let weak = ui.as_weak();
    ui.on_save_theme(move || {
        let ui = weak.unwrap();
        let dark = ui.global::<Theme>().get_dark();
        report(
            &ui,
            config::save("theme", if dark { "dark" } else { "light" }),
        );
    });

    let weak = ui.as_weak();
    ui.on_save_vim(move || {
        let ui = weak.unwrap();
        let vim = ui.global::<Settings>().get_vim();
        report(&ui, config::save("vim", vim));
    });

    let (weak, s) = (ui.as_weak(), state.clone());
    ui.on_request_day(move |offset| {
        let moved = s.move_days(offset);
        let ui = weak.unwrap();
        s.render(&ui);
        if !moved {
            ui.set_status_message(RANGE_END.into());
        }
    });

    let (weak, s) = (ui.as_weak(), state.clone());
    ui.on_request_month(move |offset| {
        let moved = s.move_months(offset);
        let ui = weak.unwrap();
        s.render(&ui);
        if !moved {
            ui.set_status_message(RANGE_END.into());
        }
    });

    let (weak, s) = (ui.as_weak(), state.clone());
    ui.on_select_cell(move |index| {
        s.select_cell(index);
        s.render(&weak.unwrap());
    });

    let (weak, s) = (ui.as_weak(), state.clone());
    ui.on_request_today(move || {
        s.go_today();
        s.render(&weak.unwrap());
    });

    let (weak, s) = (ui.as_weak(), state.clone());
    ui.on_refresh(move || s.render(&weak.unwrap()));

    // check for a new day
    let weak = ui.as_weak();
    let timer = Timer::default();
    timer.start(TimerMode::Repeated, Duration::from_secs(30), move || {
        if let Ok(now) = BsDate::today()
            && state.set_today(now)
        {
            state.render(&weak.unwrap());
        }
    });

    Ok(timer)
}
