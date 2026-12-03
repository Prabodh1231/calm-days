//! Small own repeat-rule type (no rrule crate).
use chrono::{Datelike, Duration, Months, NaiveDate};
use serde::{Deserialize, Serialize};

pub const DAY_NAMES: [&str; 7] = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Repeat {
    /// every N days
    Daily(u32),
    Weekdays,
    /// every N weeks on these days (0 = Mon .. 6 = Sun). Empty = same weekday as the start.
    Weekly { every: u32, days: Vec<u8> },
    /// day of month; 0 = "use the start date's day". Short months use their last day.
    Monthly(u32),
    /// every N months (N is 2 or more) on a day of the month; day works as in `Monthly`.
    /// A separate variant so rules saved by older versions still load.
    Months { every: u32, day: u32 },
}

/// "every N months on day D": plain `Monthly` for N = 1.
pub fn every_months(every: u32, day: u32) -> Repeat {
    if every <= 1 {
        Repeat::Monthly(day)
    } else {
        Repeat::Months { every: every.min(120), day }
    }
}

/// Fill in "the start date's day" (day 0) of a monthly rule once the start date is known.
pub fn with_start_day(rule: Repeat, start: NaiveDate) -> Repeat {
    match rule {
        Repeat::Monthly(0) => Repeat::Monthly(start.day()),
        Repeat::Months { every, day: 0 } => Repeat::Months { every, day: start.day() },
        r => r,
    }
}

pub fn days_in_month(y: i32, m: u32) -> u32 {
    let first = NaiveDate::from_ymd_opt(y, m, 1);
    let next = first.and_then(|d| d.checked_add_months(Months::new(1)));
    match (first, next) {
        (Some(a), Some(b)) => (b - a).num_days() as u32,
        _ => 28,
    }
}

/// Date in (y, m) with the given day, clamped to the month end.
pub fn month_day(y: i32, m: u32, day: u32) -> Option<NaiveDate> {
    NaiveDate::from_ymd_opt(y, m, day.max(1).min(days_in_month(y, m)))
}

fn wd(d: NaiveDate) -> u8 {
    d.weekday().num_days_from_monday() as u8
}

/// First date on or after `d` that fits the rule.
pub fn first_on_or_after(rule: &Repeat, d: NaiveDate) -> NaiveDate {
    match rule {
        Repeat::Daily(_) => d,
        Repeat::Weekdays => {
            let mut x = d;
            for _ in 0..7 {
                if wd(x) < 5 {
                    return x;
                }
                x = x.succ_opt().unwrap_or(x);
            }
            d
        }
        Repeat::Weekly { days, .. } => {
            if days.is_empty() {
                return d;
            }
            let mut x = d;
            for _ in 0..7 {
                if days.contains(&wd(x)) {
                    return x;
                }
                x = x.succ_opt().unwrap_or(x);
            }
            d
        }
        Repeat::Monthly(day) | Repeat::Months { day, .. } => {
            let day = if *day == 0 { d.day() } else { *day };
            match month_day(d.year(), d.month(), day) {
                Some(c) if c >= d => c,
                _ => next_month_day(d, 1, day).unwrap_or(d),
            }
        }
    }
}

/// The given day, `months` months after the month of `cur`.
fn next_month_day(cur: NaiveDate, months: u32, day: u32) -> Option<NaiveDate> {
    let first = NaiveDate::from_ymd_opt(cur.year(), cur.month(), 1)?;
    let nm = first.checked_add_months(Months::new(months))?;
    month_day(nm.year(), nm.month(), day)
}

/// The occurrence strictly after `cur`. `None` if past `until` or out of range.
pub fn next_date(rule: &Repeat, cur: NaiveDate, until: Option<NaiveDate>) -> Option<NaiveDate> {
    let n = match rule {
        Repeat::Daily(n) => cur.checked_add_signed(Duration::try_days((*n).clamp(1, 3650) as i64)?),
        Repeat::Weekdays => {
            let mut x = cur;
            let mut found = None;
            for _ in 0..7 {
                x = x.succ_opt()?;
                if wd(x) < 5 {
                    found = Some(x);
                    break;
                }
            }
            found
        }
        Repeat::Weekly { every, days } => {
            let every = (*every).clamp(1, 520) as i64;
            let days = if days.is_empty() { vec![wd(cur)] } else { days.clone() };
            let week0 = cur - Duration::try_days(wd(cur) as i64)?;
            let mut x = cur;
            let mut found = None;
            for _ in 0..(every * 7 + 7) {
                x = x.succ_opt()?;
                let weeks = (x - week0).num_days() / 7;
                if weeks % every == 0 && days.contains(&wd(x)) {
                    found = Some(x);
                    break;
                }
            }
            found
        }
        Repeat::Monthly(day) => next_month_day(cur, 1, if *day == 0 { cur.day() } else { *day }),
        Repeat::Months { every, day } => next_month_day(cur, (*every).clamp(1, 120), if *day == 0 { cur.day() } else { *day }),
    }?;
    match until {
        Some(u) if n > u => None,
        _ => Some(n),
    }
}

fn ordinal(n: u32) -> String {
    let suf = match (n % 100, n % 10) {
        (11..=13, _) => "th",
        (_, 1) => "st",
        (_, 2) => "nd",
        (_, 3) => "rd",
        _ => "th",
    };
    format!("{n}{suf}")
}

/// Plain-words form. The parser can read it back (used by the editable chip).
pub fn describe(rule: &Repeat) -> String {
    match rule {
        Repeat::Daily(1) => "every day".into(),
        Repeat::Daily(n) => format!("every {n} days"),
        Repeat::Weekdays => "every weekday".into(),
        Repeat::Weekly { every, days } => {
            let base = if *every <= 1 { "every week".to_string() } else { format!("every {every} weeks") };
            if days.is_empty() {
                base
            } else {
                let names: Vec<&str> = days.iter().filter_map(|d| DAY_NAMES.get(*d as usize).copied()).collect();
                format!("{base} on {}", names.join(" and "))
            }
        }
        Repeat::Monthly(0) => "every month".into(),
        Repeat::Monthly(d) => format!("every month on the {}", ordinal(*d)),
        Repeat::Months { every, day: 0 } => format!("every {every} months"),
        Repeat::Months { every, day } => format!("every {every} months on the {}", ordinal(*day)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn daily_and_interval() {
        assert_eq!(next_date(&Repeat::Daily(1), d(2026, 12, 31), None), Some(d(2027, 1, 1)));
        assert_eq!(next_date(&Repeat::Daily(3), d(2026, 2, 27), None), Some(d(2026, 3, 2)));
    }

    #[test]
    fn weekdays_skip_weekend() {
        // 2026-11-27 is a Friday
        assert_eq!(next_date(&Repeat::Weekdays, d(2026, 11, 27), None), Some(d(2026, 11, 30)));
    }

    #[test]
    fn weekly_two_days_and_every_two_weeks() {
        let r = Repeat::Weekly { every: 1, days: vec![0, 2] }; // Mon, Wed
        assert_eq!(next_date(&r, d(2026, 11, 23), None), Some(d(2026, 11, 25))); // Mon -> Wed
        assert_eq!(next_date(&r, d(2026, 11, 25), None), Some(d(2026, 11, 30))); // Wed -> Mon
        let r2 = Repeat::Weekly { every: 2, days: vec![] };
        assert_eq!(next_date(&r2, d(2026, 11, 23), None), Some(d(2026, 12, 7)));
    }

    #[test]
    fn monthly_31st_uses_month_end_and_recovers() {
        let r = Repeat::Monthly(31);
        assert_eq!(next_date(&r, d(2026, 1, 31), None), Some(d(2026, 2, 28)));
        assert_eq!(next_date(&r, d(2026, 2, 28), None), Some(d(2026, 3, 31)));
        assert_eq!(next_date(&r, d(2026, 3, 31), None), Some(d(2026, 4, 30)));
        assert_eq!(next_date(&r, d(2028, 1, 31), None), Some(d(2028, 2, 29)));
    }

    #[test]
    fn every_two_and_three_months_keep_their_interval() {
        let r = every_months(2, 1);
        assert_eq!(r, Repeat::Months { every: 2, day: 1 });
        assert_eq!(first_on_or_after(&r, d(2026, 12, 3)), d(2027, 1, 1));
        assert_eq!(next_date(&r, d(2027, 1, 1), None), Some(d(2027, 3, 1)));
        assert_eq!(next_date(&r, d(2027, 11, 1), None), Some(d(2028, 1, 1)));
        // the 31st every 3 months uses the month end and comes back
        let q = Repeat::Months { every: 3, day: 31 };
        assert_eq!(next_date(&q, d(2026, 1, 31), None), Some(d(2026, 4, 30)));
        assert_eq!(next_date(&q, d(2026, 4, 30), None), Some(d(2026, 7, 31)));
        assert_eq!(every_months(1, 15), Repeat::Monthly(15));
        assert_eq!(with_start_day(Repeat::Months { every: 2, day: 0 }, d(2026, 12, 3)), Repeat::Months { every: 2, day: 3 });
        assert_eq!(describe(&Repeat::Months { every: 2, day: 1 }), "every 2 months on the 1st");
    }

    #[test]
    fn until_stops_series() {
        let r = Repeat::Daily(1);
        assert_eq!(next_date(&r, d(2026, 12, 20), Some(d(2026, 12, 20))), None);
        assert_eq!(next_date(&r, d(2026, 12, 19), Some(d(2026, 12, 20))), Some(d(2026, 12, 20)));
    }

    #[test]
    fn first_on_or_after_rules() {
        assert_eq!(first_on_or_after(&Repeat::Monthly(15), d(2026, 11, 20)), d(2026, 12, 15));
        assert_eq!(first_on_or_after(&Repeat::Monthly(15), d(2026, 11, 15)), d(2026, 11, 15));
        assert_eq!(first_on_or_after(&Repeat::Weekdays, d(2026, 11, 28)), d(2026, 11, 30));
    }
}
