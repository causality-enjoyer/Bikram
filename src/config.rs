//! Saved settings in config.json
//!
//! A missing file or key means the default; saving changes one key and keeps the rest
use std::error::Error;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use chrono::Weekday;
use serde_json::{Map, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeChoice {
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub vim: bool,
    pub devanagari: bool,
    pub theme: ThemeChoice,
    pub week_start: Weekday,
    pub weekend: Vec<Weekday>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            vim: false,
            devanagari: false,
            theme: ThemeChoice::System,
            week_start: Weekday::Mon,
            weekend: vec![Weekday::Sat, Weekday::Sun],
        }
    }
}

fn path() -> Option<PathBuf> {
    Some(dirs::config_dir()?.join("bikram").join("config.json"))
}

/// the file has a json object;
/// empty if there is no file yet
fn read(path: &Path) -> Result<Map<String, Value>, Box<dyn Error>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(serde_json::from_str(&text)?),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Map::new()),
        Err(e) => Err(e.into()),
    }
}

/// reads one key;
/// a bad value is noted in `bad` and ignored
fn key<T>(
    map: &Map<String, Value>,
    name: &'static str,
    parse: impl Fn(&Value) -> Option<T>,
    bad: &mut Vec<&'static str>,
) -> Option<T> {
    let parsed = parse(map.get(name)?);
    if parsed.is_none() {
        bad.push(name);
    }
    parsed
}

fn weekday(value: &Value) -> Option<Weekday> {
    value.as_str()?.parse().ok()
}

fn load_from(path: &Path) -> (Config, Option<String>) {
    let mut config = Config::default();
    let map = match read(path) {
        Ok(map) => map,
        Err(e) => {
            eprintln!("{}: {e}", path.display());
            return (config, Some("config.json is broken; using defaults".into()));
        }
    };

    let mut bad = Vec::new();
    if let Some(v) = key(&map, "vim", Value::as_bool, &mut bad) {
        config.vim = v;
    }

    let numerals = |v: &Value| match v.as_str()? {
        "latin" => Some(false),
        "devanagari" => Some(true),
        _ => None,
    };

    if let Some(v) = key(&map, "numerals", numerals, &mut bad) {
        config.devanagari = v;
    }
    let theme = |v: &Value| match v.as_str()? {
        "system" => Some(ThemeChoice::System),
        "light" => Some(ThemeChoice::Light),
        "dark" => Some(ThemeChoice::Dark),
        _ => None,
    };

    if let Some(v) = key(&map, "theme", theme, &mut bad) {
        config.theme = v;
    }
    if let Some(v) = key(&map, "week_start", weekday, &mut bad) {
        config.week_start = v;
    }

    let days = |v: &Value| {
        v.as_array()?
            .iter()
            .map(weekday)
            .collect::<Option<Vec<_>>>()
    };

    if let Some(v) = key(&map, "weekend_days", days, &mut bad) {
        config.weekend = v;
    }

    let warning = (!bad.is_empty()).then(|| format!("config.json: check {}", bad.join(", ")));
    (config, warning)
}

/// the settings, plus a warning to show if something was wrong
pub fn load() -> (Config, Option<String>) {
    path().map_or_else(|| (Config::default(), None), |p| load_from(&p))
}

fn save_to(path: &Path, name: &str, value: Value) -> Result<(), Box<dyn Error>> {
    // a broken file is an error here;
    // so its never overwritten
    let mut map = read(path)?;
    map.insert(name.to_string(), value);

    // write through a symlink (dotfiles) instead of replacing it
    let target = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    if let Some(dir) = target.parent() {
        fs::create_dir_all(dir)?;
    }
    // write beside the file then rename
    let temp = target.with_extension("json.tmp");
    fs::write(&temp, serde_json::to_string_pretty(&map)? + "\n")?;
    fs::rename(&temp, &target)?;
    Ok(())
}

pub fn save(name: &str, value: impl Into<Value>) -> Result<(), Box<dyn Error>> {
    save_to(&path().ok_or("no config folder")?, name, value.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let file = format!("bikram-{}-{name}.json", std::process::id());
        std::env::temp_dir().join(file)
    }

    #[test]
    fn missing_file_gives_defaults() {
        assert_eq!(load_from(&temp("none")), (Config::default(), None));
    }

    #[test]
    fn saving_keeps_other_keys() {
        let p = temp("keep");
        fs::write(&p, r#"{"mine": 1, "vim": true}"#).unwrap();
        save_to(&p, "vim", false.into()).unwrap();
        let map = read(&p).unwrap();
        assert_eq!(map["mine"], 1);
        assert_eq!(map["vim"], false);
        fs::remove_file(p).unwrap();
    }

    #[test]
    fn broken_file_is_left_alone() {
        let p = temp("broken");
        fs::write(&p, "{ nope").unwrap();
        assert!(load_from(&p).1.is_some());
        assert!(save_to(&p, "vim", true.into()).is_err());
        assert_eq!(fs::read_to_string(&p).unwrap(), "{ nope");
        fs::remove_file(p).unwrap();
    }

    #[test]
    fn bad_value_only_resets_that_key() {
        let p = temp("bad");
        fs::write(&p, r#"{"vim": "yes", "week_start": "sunday"}"#).unwrap();
        let (config, warning) = load_from(&p);
        assert!(!config.vim);
        assert_eq!(config.week_start, Weekday::Sun);
        assert_eq!(warning.unwrap(), "config.json: check vim");
        fs::remove_file(p).unwrap();
    }
}
