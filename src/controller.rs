//! App state
//!
use std::cell::Cell;
use std::error::Error;
use std::rc::Rc;
use std::time::Duration;

use slint::{ComponentHandle, Timer, TimerMode};

use crate::AppWindow;
use crate::calendar::BsDate;
use crate::month_view;

/// Shown when a move would leave the table
const RANGE_END: &str = "end of calendar range";

struct State {
    today: Cell<BsDate>,
    /// any daate in the month on screen
    anchor: Cell<BsDate>,
}

impl State {
    fn render(&self, ui: &AppWindow) {
        month_view::show(ui, self.anchor.get(), self.today.get()).expect("a valid date");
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
        if let Some(date) = month_view::date_at(self.anchor.get(), self.today.get(), index) {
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

/// Draws the first month and hooks up the callbacks;
/// the returned timer stops if it is dropped
pub fn connect(ui: &AppWindow) -> Result<Timer, Box<dyn Error>> {
    let today = BsDate::today()?;
    let state = Rc::new(State {
        today: Cell::new(today),
        anchor: Cell::new(today),
    });
    state.render(ui);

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
