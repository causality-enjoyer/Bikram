//! Text formaatting
//!
use chrono::{Datelike, NaiveDate};

/// Day of the Ad month, with the month name on the 1st
pub fn ad_label(date: NaiveDate) -> String {
    if date.day() == 1 {
        date.format("%-d %b").to_string() // "1 Jan"
    } else {
        date.day().to_string() // "2"
    }
}

/// Writes a number in Latin or Devaanagari digits
pub fn numerals(n: impl ToString, devanagari: bool) -> String {
    let text = n.to_string();
    if !devanagari {
        return text;
    }
    text.chars()
        .map(|c| match c.to_digit(10) {
            Some(d) => char::from_u32(0x0966 + d).expect("a Devanagari digit"),
            None => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn convert_digits() {
        assert_eq!(numerals(2083, true), "२०८३");
        assert_eq!(numerals(2083, false), "2083");
    }

    #[test]
    fn names_the_month_on_the_first() {
        let date = |d| NaiveDate::from_ymd_opt(2027, 1, d).unwrap();
        assert_eq!(ad_label(date(1)), "1 Jan");
        assert_eq!(ad_label(date(2)), "2");
    }
}
