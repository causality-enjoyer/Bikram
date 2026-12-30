//! The calendar grid: every view (month, week, N weeks) is a run of whole weeks.
//!
//! A view only decides *where the run starts* and *how many weeks it has*.
//! The frontend renders the result and does no date arithmetic of its own.

use chrono::{Datelike, Duration, NaiveDate, Weekday};
use serde::{Deserialize, Serialize};

use super::{BsDate, BsMonth, BsRange, DateError};

/// Upper bound for `ViewKind::Weeks`, so a bad request can't build a huge grid.
pub const MAX_WEEKS: u8 = 12;

/// Which run of weeks to show around the anchor date
///
/// JSON form: `{ "kind": "month" }` or `{ "kind": "weeks", "count": 4}`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ViewKind {
    /// A single day: a grid with one row of one cell
    Day,
    /// The weeks covering the anchor's whole BS month (4 to 6 rows)
    Month,
    /// `count` weeks starting at the week that contains the anchor
    /// `Weeks { cout: 1}` is theh week view
    Weeks { count: u8 },
    /// The anchor's whole BS year, treated as like `Month`
    Year,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct DayCell {
    pub bs: Option<BsDate>,
    pub ad: NaiveDate,
    pub weekday: Weekday,
    /// Month view: belongs to the anchor's month (false = leading/trailing day)
    /// Week views: always true
    pub in_focus: bool,
    pub is_today: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Grid {
    pub anchor: BsDate,
    pub anchor_month: BsMonth,
    pub today: BsDate,
    /// First to last cell, inclusive
    pub range: BsRange,
    /// Each inner vec has exactly 7 cells (1 in Day view)
    pub weeks: Vec<Vec<DayCell>>,
}

pub fn build_grid(
    anchor: BsDate,
    view: ViewKind,
    week_start: Weekday,
    today: BsDate,
) -> Result<Grid, DateError> {
    // Gregorian arithmetic never leaves chrono's range here, so it can't fail like when
    // purely relying in BS at table edges.
    let back = |d: NaiveDate| Duration::days(d.weekday().days_since(week_start) as i64);

    let (start, cell_count, row_len) = match view {
        ViewKind::Month | ViewKind::Year => {
            let first = anchor.first_of_month().to_ad();
            let last = anchor.last_of_month().to_ad();
            let start = first - back(first);
            let end = last - back(last) + Duration::days(6);
            (start, (end - start).num_days() + 1, 7)
        }
        ViewKind::Weeks { count } => {
            let a = anchor.to_ad();
            (a - back(a), count.clamp(1, MAX_WEEKS) as i64 * 7, 7)
        }
        ViewKind::Day => (anchor.to_ad(), 1, 1),
    };

    let cells: Vec<DayCell> = (0..cell_count)
        .map(|i| {
            let ad = start + Duration::days(i);
            let bs = BsDate::from_ad(ad).ok();
            DayCell {
                bs,
                ad,
                weekday: ad.weekday(),
                in_focus: match view {
                    ViewKind::Month | ViewKind::Year => {
                        bs.is_some_and(|b| b.year() == anchor.year() && b.month() == anchor.month())
                    }
                    ViewKind::Weeks { .. } | ViewKind::Day => bs.is_some(),
                },
                is_today: bs == Some(today),
            }
        })
        .collect();

    // The part of the grid that exists in the table (anchor always in it)
    let first = cells.iter().find_map(|c| c.bs).unwrap_or(anchor);
    let last = cells.iter().rev().find_map(|c| c.bs).unwrap_or(anchor);
    let range = BsRange::new(first, last).expect("first <= last by construction");

    let weeks = cells.chunks(row_len).map(<[DayCell]>::to_vec).collect();

    Ok(Grid {
        anchor,
        anchor_month: anchor.month_name(),
        today,
        range,
        weeks,
    })
}

/// All 12 months of one BS year, each a normal month `Grid`
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct YearGrid {
    pub anchor: BsDate,
    pub today: BsDate,
    /// Baisakh..Chaitra; padding cells are present
    pub months: Vec<Grid>,
}

pub fn build_year(
    anchor: BsDate,
    week_start: Weekday,
    today: BsDate,
) -> Result<YearGrid, DateError> {
    let months = (1..=12u8)
        .map(|m| {
            build_grid(
                BsDate::new(anchor.year(), m, 1)?,
                ViewKind::Month,
                week_start,
                today,
            )
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(YearGrid {
        anchor,
        today,
        months,
    })
}

/// Moves the anchor by `steps` view-lengths
/// Month: calendar months (day clamps if thhe target month is shorter)
/// Weeks: `count * 7` days per step.
pub fn shift_anchor(anchor: BsDate, view: ViewKind, steps: i32) -> Result<BsDate, DateError> {
    match view {
        ViewKind::Month => anchor.add_months(steps),
        ViewKind::Weeks { count } => {
            let days = count.clamp(1, MAX_WEEKS) as i64 * 7 * steps as i64;
            anchor.add_days(days)
        }
        ViewKind::Year => anchor.add_years(steps),
        ViewKind::Day => anchor.add_days(steps as i64),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bs(y: i32, m: u8, d: u8) -> BsDate {
        BsDate::new(y, m, d).unwrap()
    }

    fn ad(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    const TODAY: fn() -> BsDate = || bs(2083, 7, 25);

    #[test]
    fn month_view_pads_to_whole_weeks() {
        // 1 Baisakh 2081 = 2024-04-13, a Saturday; the month has 31 days.
        let g = build_grid(bs(2081, 1, 10), ViewKind::Month, Weekday::Mon, TODAY()).unwrap();
        assert_eq!(g.weeks.len(), 6); // 5 leading + 31 + 0 trailing = 36 -> 6 rows
        assert_eq!(g.weeks[0][0].ad, ad(2024, 4, 8)); // Monday before
        assert_eq!(g.weeks[0][5].bs, Some(bs(2081, 1, 1)));
        assert_eq!(g.weeks.iter().flatten().filter(|c| c.in_focus).count(), 31);

        let g = build_grid(bs(2081, 1, 10), ViewKind::Month, Weekday::Sun, TODAY()).unwrap();
        assert_eq!(g.weeks[0][0].ad, ad(2024, 4, 7)); // Sunday before
    }

    #[test]
    fn every_month_is_well_formed() {
        for ws in [Weekday::Mon, Weekday::Sun] {
            for y in 2000..=2090 {
                for m in 1..=12u8 {
                    let anchor = bs(y, m, 1);
                    let g = build_grid(anchor, ViewKind::Month, ws, TODAY()).unwrap();
                    assert!((5..=6).contains(&g.weeks.len()), "{y}-{m}");
                    assert!(g.weeks.iter().all(|w| w.len() == 7));
                    assert_eq!(g.weeks[0][0].weekday, ws);
                    let focus = g.weeks.iter().flatten().filter(|c| c.in_focus).count();
                    assert_eq!(focus, BsDate::days_in_month(y, m).unwrap() as usize);
                }
            }
        }
    }

    #[test]
    fn cells_are_contiguous() {
        let g = build_grid(bs(2082, 12, 15), ViewKind::Month, Weekday::Mon, TODAY()).unwrap();
        let cells: Vec<_> = g.weeks.iter().flatten().collect();
        for pair in cells.windows(2) {
            assert_eq!(pair[1].ad.signed_duration_since(pair[0].ad).num_days(), 1);
        }
    }

    #[test]
    fn weeks_view() {
        let anchor = bs(2083, 7, 25);
        let g = build_grid(anchor, ViewKind::Weeks { count: 4 }, Weekday::Mon, TODAY()).unwrap();
        assert_eq!(g.weeks.len(), 4);
        assert!(g.range.contains(anchor));
        assert_eq!(g.weeks[0][0].weekday, Weekday::Mon);
        assert!(g.weeks.iter().flatten().all(|c| c.in_focus));
    }

    #[test]
    fn week_count_is_clamped() {
        let a = bs(2083, 7, 25);
        let n = |count| {
            build_grid(a, ViewKind::Weeks { count }, Weekday::Mon, TODAY())
                .unwrap()
                .weeks
                .len()
        };
        assert_eq!(n(0), 1);
        assert_eq!(n(200), MAX_WEEKS as usize);
    }

    #[test]
    fn today_is_flagged_once_or_never() {
        let g = build_grid(bs(2083, 7, 1), ViewKind::Month, Weekday::Mon, TODAY()).unwrap();
        assert_eq!(g.weeks.iter().flatten().filter(|c| c.is_today).count(), 1);
        assert_eq!(g.anchor_month, BsMonth::Kartik);

        let g = build_grid(bs(2083, 3, 1), ViewKind::Month, Weekday::Mon, TODAY()).unwrap();
        assert_eq!(g.weeks.iter().flatten().filter(|c| c.is_today).count(), 0);
    }

    #[test]
    fn table_edges_pad_with_empty_cells() {
        for ws in [Weekday::Mon, Weekday::Sun] {
            for anchor in [BsDate::MIN, BsDate::MAX] {
                let g = build_grid(anchor, ViewKind::Month, ws, TODAY()).unwrap();
                let cells: Vec<_> = g.weeks.iter().flatten().collect();
                // cells inside the table form one contiguous block
                assert!(
                    cells
                        .iter()
                        .skip_while(|c| c.bs.is_none())
                        .skip_while(|c| c.bs.is_some())
                        .all(|c| c.bs.is_none())
                );
                assert!(cells.iter().filter(|c| c.bs.is_none()).all(|c| !c.in_focus));
                assert!(g.range.contains(anchor));
            }
        }
        let g = build_grid(BsDate::MIN, ViewKind::Month, Weekday::Mon, TODAY()).unwrap();
        assert_eq!(g.range.start(), BsDate::MIN);
        let g = build_grid(
            BsDate::MAX,
            ViewKind::Weeks { count: 12 },
            Weekday::Mon,
            TODAY(),
        )
        .unwrap();
        assert_eq!(g.range.end(), BsDate::MAX);
    }

    #[test]
    fn view_kind_json_shape() {
        let m: ViewKind = serde_json::from_str(r#"{"kind":"month"}"#).unwrap();
        assert_eq!(m, ViewKind::Month);
        let w: ViewKind = serde_json::from_str(r#"{"kind":"weeks","count":4}"#).unwrap();
        assert_eq!(w, ViewKind::Weeks { count: 4 });
    }
    #[test]
    fn shift_month_wraps_years() {
        assert_eq!(
            shift_anchor(bs(2083, 7, 25), ViewKind::Month, 1).unwrap(),
            bs(2083, 8, 25)
        );
        assert_eq!(
            shift_anchor(bs(2082, 12, 15), ViewKind::Month, 1).unwrap(),
            bs(2083, 1, 15)
        );
        assert_eq!(
            shift_anchor(bs(2083, 1, 15), ViewKind::Month, -1).unwrap(),
            bs(2082, 12, 15)
        );
    }

    #[test]
    fn shift_weeks_moves_whole_view_lengths() {
        let a = bs(2083, 7, 25);
        let v = ViewKind::Weeks { count: 2 };
        assert_eq!(a.days_until(shift_anchor(a, v, 1).unwrap()), 14);
        assert_eq!(a.days_until(shift_anchor(a, v, -1).unwrap()), -14);
    }

    #[test]
    fn shift_past_table_edge_errors() {
        let r = shift_anchor(BsDate::MIN, ViewKind::Month, -1);
        assert_eq!(r.unwrap_err(), DateError::OutOfRange);
        let r = shift_anchor(BsDate::MIN, ViewKind::Weeks { count: 1 }, -1);
        assert_eq!(r.unwrap_err(), DateError::OutOfRange);
    }
    #[test]
    fn year_has_twelve_well_formed_months() {
        let y = build_year(bs(2083, 7, 25), Weekday::Mon, TODAY()).unwrap();
        assert_eq!(y.months.len(), 12);
        for (i, m) in y.months.iter().enumerate() {
            assert_eq!(m.anchor, bs(2083, i as u8 + 1, 1));
        }
        let focus: Vec<_> = y
            .months
            .iter()
            .flat_map(|m| m.weeks.iter().flatten())
            .filter(|c| c.in_focus)
            .collect();
        assert_eq!(focus.len(), BsDate::days_in_year(2083).unwrap() as usize);
        // padding cells can repeat today, so only count in-focus ones
        assert_eq!(focus.iter().filter(|c| c.is_today).count(), 1);
    }

    #[test]
    fn year_works_at_table_edges() {
        for a in [BsDate::MIN, BsDate::MAX] {
            assert_eq!(
                build_year(a, Weekday::Mon, TODAY()).unwrap().months.len(),
                12
            );
        }
    }

    #[test]
    fn shift_year() {
        assert_eq!(
            shift_anchor(bs(2083, 7, 25), ViewKind::Year, 1).unwrap(),
            bs(2084, 7, 25)
        );
        assert_eq!(
            shift_anchor(BsDate::MIN, ViewKind::Year, -1).unwrap_err(),
            DateError::OutOfRange
        );
        let y: ViewKind = serde_json::from_str(r#"{"kind":"year"}"#).unwrap();
        assert_eq!(y, ViewKind::Year);
    }

    #[test]
    fn day_view_is_one_cell() {
        let a = bs(2083, 7, 25);
        let g = build_grid(a, ViewKind::Day, Weekday::Mon, TODAY()).unwrap();
        assert_eq!((g.weeks.len(), g.weeks[0].len()), (1, 1));
        assert_eq!(g.weeks[0][0].bs, Some(a));
        assert!(g.weeks[0][0].is_today);
        assert_eq!(shift_anchor(a, ViewKind::Day, -3).unwrap(), bs(2083, 7, 22));
        let v: ViewKind = serde_json::from_str(r#"{"kind":"day"}"#).unwrap();
        assert_eq!(v, ViewKind::Day);
    }
}
