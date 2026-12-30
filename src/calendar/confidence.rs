use super::FIRST_YEAR;
use crate::calendar::{
    data::{ATTESTED_THROUGH, PUBLISHED_THROUGH},
    table::LAST_YEAR,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Confidence {
    /// Confirmed by multiple sources
    Attested,
    /// Officially published, not independently cross-checked
    Published,
    /// Extrapolated from patterns; may change.
    Provisional,
}

pub fn confidence(year: i32) -> Option<Confidence> {
    match year {
        y if !(FIRST_YEAR..=LAST_YEAR).contains(&y) => None,
        y if y <= ATTESTED_THROUGH => Some(Confidence::Attested),
        y if y <= PUBLISHED_THROUGH => Some(Confidence::Published),
        _ => Some(Confidence::Provisional),
    }
}
