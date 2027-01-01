# Bikram

<div align=center>

[![Rust](https://img.shields.io/badge/Rust-edition%202024-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Made with Slint](https://img.shields.io/badge/Made_with-Slint_1.19-2379F4?logo=slint&logoColor=white)](https://slint.dev)
[![chrono](https://img.shields.io/badge/chrono-0.4-dea584?logo=rust&logoColor=black)](https://crates.io/crates/chrono)

[![Noto and Literata](https://img.shields.io/badge/Fonts-Noto_%2B_Literata-4285F4?logo=googlefonts&logoColor=white)](#license)
[![Arch Linux](https://img.shields.io/badge/Built_on-Arch_Linux-1793D1?logo=archlinux&logoColor=white)](https://archlinux.org)
[![Zed](https://img.shields.io/badge/Edited_in-Zed-084CCF?logo=zedindustries&logoColor=white)](https://zed.dev)

[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue?logo=gnu&logoColor=white)](LICENSE)

</div>

A Nepali (Bikram Sambat) Calendar app for the desktop, written in Rust with a Slint UI.

It rebuilds an unfinished Tauri + Svelte app, that i may not have uploaded here on github, might do it, if i ever get to it. I wanted to learn Rust and wanted something akin to native feel, so here it is, with Slint UI. Also, makes it easier to reuse the same code for windows or mac.

## Basic Features (so far)

- Shows a BS Month, with the AD Date in every cell
- Covers BS 2000 to 2090; years from 2084 are marked **provisional** as they are not yet "fully" published
- Highlights today (Nepal time; UTC+05:45) and weekends (needs some styling tweaks)
- Keyboard navigation, with optional Vim keys (me likes vim bindings)
- Saves settings to a `config.json` file

### TODOs

1. User Events integration:
    - no setup for how user events will be defined in rust or in ui.
2. Views
    - currently, only single month view is there,
    - need to add year, week, and maybe a day view as well
    - will take heavy inspiration from 'Thunderbird'
3. Calendar's events
    - Nepali calendar has to put up multiple culture's multiple festivals that needs its own DB or table
    - without it, the calendar is just useless
4. Task
    - I'd also would rather have my task organized in this place as well
    - so I still need to see how well i can manage that
    - some part of code exist in the old svelte project, but need to refine/review it.
5. Import/Export
    - I haven't even begun to think about how/what standard to go through for importing/exporting events
    - but i will do this

These are the 5 main issues that i still need to build for. We'll see if anything else is appended to the list.

## Keys

| Action | Always | Vim Mode |
| -----  | -- | -- |
| Previous / next day |  `←` `→` | `h` `l` |
| Previous / next week | `↑` `↓` | `k` `j` |
| Previous / next month | `PageUp` `PageDown` | `H` `L` |
| Previous / next year | `Shift` + `PageUp` `PageDown` | `K` `J` |
| Today | `t` `T` |  |
| Switch numerals | `n` | |
| Switch theme | `v` | |

NOTE:
i was thinking of theme as `m` when/if i get to visual mode. theme binding could have breaking change.

## Build and run

You need [Rust](https://rustup.rs) 1.96 or newer

Because i'm on arch:

```sh
sudo pacman -S --needed git rustup base-devel fontconfig libxkbcommon
rustup default stable
```

then
```sh
git clone https://github.com/causality-enjoyer/bikram.git --depth=1
cd bikram
cargo run --release
```

To install it as `bikram` command (in `~/.cargo/bin`):

```sh
cargo install --path . --locked
```

Run the tests with

```sh
cargo test
```

All development plans and execution will happen on linux.

NOTE:
Windows and MacOS are goals, but have not been tested/configured.

## Settings

The file is `bikram/config.json` inside your config folder. I plan to make a dedicated settings panel(?) inside the app, but for now, config alone works!

| OS | Path |
| -- | -- |
| Linux | `~/.config/bikram/config.json` |
| macOS | `~/Library/Application Support/bikram/config.json` |
| Windows | `%APPDATA%\bikram\config.json` |

The app creates it the first time you change a setting by itself. Every key is optional for the json.

```json
{
	"vim": false,
	"numerals": "latin",
	"theme": "system",
	"week_start": "monday",
	"weekend_days": ["saturday", "sunday"]
}
```
I think i'll also provide a `schema` field later on (helpful if lsp/language support exists in your editor)

| Key | Values |
| -- | -- |
| `vim` | `true`, `false` |
| `numerals` | `"latin"`, `"devanagari"` |
| `theme` | `"system"`, `"light"`, `"dark"` |
| `week_start` | a weekday name |
| `weekend_days` | a list of weekday names |

## Repo Structure

```text
bikram/
|-- src/
|  |-- main.rs          entry point
|  |-- controller.rs    app state, callbacks, day-change timer
|  |-- month_view.rs    turns a calendar month into UI data
|  |-- format.rs        AD labels and numerals
|  |-- config.rs        reads and saves config.json
|  |-- calendar/        BS date logic, no UI code
|-- ui/
|  |-- app-window.slint window, keys, fonts
|  |-- theme.slint      colors
|  |-- types.slint      data shared with Rust
|  |-- components/      toolbar, month grid, day cell, button, status line
|-- fonts/              bundled fonts and their licenses
|-- build.rs            compiles the Slint UI
```

## Credits

Month length data comes from [yogeshojha/patro](https://github.com/yogeshojha/patro).
I have checked 2083+-5 years to check validity. I will completely check each and every month length one by one before a proper v 1.0.0 release.

## AI Usage Disclosure

I have used claude for primarily 4 things:

1. **All tests** written are by claude, and are verbatim copy-pasted blindly.
2. Helping with Rust part extensively: I have written some C projects but rust seems to be an entirely separate beast with its ownership rules, and strict compiler checks. I'm still figuring out much of the rust's world. And I have accepted that no matter what i write, claude seems to be doing it better, so parts of rust code will be AI-generated, and i'm learning from that.
3. Guiding me through how slint is functioning, but i'd wager, that i've got this part locked down now.
4. Proofread docs (readme's and wiki)

One thing to be assured:
I have not copy-pasted anything (aside from test and month length from **patro**). I write each line by hand and i can assure that there is human thoughts and cognition behind this project.

## License

The code is licensed under the [GNU GPL v3](LICENSE).

The bundled Noto Sans, Noto Sans Devanagari and Literata fonts are under the SIL Open Font License; see the `OFL-*.txt` files in [`fonts/`](fonts/).
