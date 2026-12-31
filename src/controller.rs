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

struct State {
    today: Cell<BsDate>,
    /// any daate in the month on screen
    anchor: Cell<BsDate>,
}

impl State {
    fn render(&self, ui: &AppWindow) {
        month_view::show(ui, self.anchor.get(), self.today.get()).expect("a valid date");
    }

    fn move_months(&self, offset: i32) {
        // fails only past the ends of the table; stay where we are
        if let Ok(next) = self.anchor.get().add_months(offset) {
            self.anchor.set(next);
        }
    }

    fn go_today(&self) {
        self.anchor.set(self.today.get());
    }

    fn set_today(&self, new_today: BsDate) -> bool {
        let old_today = self.today.replace(new_today);
        // if we were looking at the current month, follow it into the next
        if self.anchor.get().first_of_month() == old_today.first_of_month() {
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
    ui.on_request_month(move |offset| {
        s.move_months(offset);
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
