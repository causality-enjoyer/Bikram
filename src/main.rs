// Prevent console window in addition to Slint window in Windows release builds when, e.g., starting the app via file manager. Ignored on other platforms.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use slint::{ModelRc, VecModel};

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
	let ui = AppWindow::new()?;

	let blanks = 2;
	let days: Vec<Day> = (1..=30)
		.map(|day| {
			let column = (day - 1 + blanks) % 7;
			Day {
				day,
				is_today: day == 15,
				is_weekend: column >= 5,
			}
		})
		.collect();

	ui.set_blanks(blanks);
	ui.set_days(ModelRc::new(VecModel::from(days)));

	ui.run()
}
