//! Opening hours in OpenStreetMap's `opening_hours` syntax, for Eat out near
//! me's "open now".
//!
//! Only the common forms are read: weekdays and ranges of them ("Mo-Fr",
//! "Sa,Su", "Fr-Mo"), times and lists of them ("07:00-15:00",
//! "11:30-14:00,17:00-21:00", "17:00-02:00" past midnight), "off" or
//! "closed", and "24/7". Rules are separated by ";", and a later rule
//! replaces an earlier one on its days. Days no rule names are closed.
//!
//! Public and school holiday rules ("PH off") are skipped, since the app
//! doesn't know the holidays. Anything else (months, dates, weeks, open
//! ends, comments) makes the whole value unreadable, so the hours show as
//! unknown rather than wrong.

/// Minutes in a day.
const DAY: u16 = 24 * 60;

const WEEKDAYS: [&str; 7] = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];

/// A week of opening times: for each day from Monday, the times it opens,
/// as minutes from that day's midnight. An end past 24:00 runs into the next
/// day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hours {
    days: [Vec<(u16, u16)>; 7],
}

/// Whether a place is open at a moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Open around the clock.
    AlwaysOpen,
    /// Open until this many minutes after today's midnight (more than a
    /// day's worth when it closes after midnight).
    OpenUntil(u16),
    /// Closed; opens again this many days from today, at this minute of
    /// that day.
    OpensAt { days: u8, minute: u16 },
    /// Closed all week.
    Closed,
}

impl Hours {
    /// Reads an `opening_hours` value, or `None` if it uses anything this
    /// doesn't understand.
    pub fn parse(text: &str) -> Option<Hours> {
        let text = text.trim();
        if text.is_empty() {
            return None;
        }
        let mut days: [Vec<(u16, u16)>; 7] = Default::default();
        let mut any = false;
        for rule in text.split(';').map(str::trim).filter(|r| !r.is_empty()) {
            if rule == "24/7" {
                days = std::array::from_fn(|_| vec![(0, DAY)]);
                any = true;
                continue;
            }
            let (selected, times) = rule_parts(rule)?;
            let Some(selected) = selected else {
                // A holiday-only rule.
                continue;
            };
            for day in selected {
                days[day] = times.clone();
            }
            any = true;
        }
        any.then_some(Hours { days })
    }

    /// The status at `minute` minutes into the day, on `weekday` (0 is
    /// Monday).
    pub fn status(&self, weekday: usize, minute: u16) -> Status {
        let weekday = weekday % 7;
        if self.days.iter().all(|d| d == &[(0, DAY)]) {
            return Status::AlwaysOpen;
        }
        // Still open from yesterday, past midnight.
        let yesterday = (weekday + 6) % 7;
        let carried = self.days[yesterday]
            .iter()
            .filter(|(_, end)| *end > DAY && minute < end - DAY)
            .map(|(_, end)| end - DAY);
        let today = self.days[weekday]
            .iter()
            .filter(|(start, end)| *start <= minute && minute < *end)
            .map(|(_, end)| *end);
        if let Some(until) = carried.chain(today).max() {
            return Status::OpenUntil(self.through(weekday, until));
        }
        for ahead in 0..=7u8 {
            let day = (weekday + usize::from(ahead)) % 7;
            let next = self.days[day]
                .iter()
                .map(|(start, _)| *start)
                .filter(|start| ahead > 0 || *start > minute)
                .min();
            if let Some(start) = next {
                return Status::OpensAt {
                    days: ahead,
                    minute: start,
                };
            }
        }
        Status::Closed
    }

    /// When a stretch open until `until` on `weekday` really ends, following
    /// a range that ends at midnight into the next day's range that starts
    /// then.
    fn through(&self, weekday: usize, until: u16) -> u16 {
        if until == DAY {
            let next = (weekday + 1) % 7;
            if let Some((_, end)) = self.days[next].iter().find(|(start, _)| *start == 0) {
                return DAY + (*end).min(DAY);
            }
        }
        until
    }
}

impl Status {
    pub fn is_open(self) -> bool {
        matches!(self, Status::AlwaysOpen | Status::OpenUntil(_))
    }

    /// "Open 24 hours", "Open until 9 pm", "Closed · opens 7 am tomorrow",
    /// "Closed · opens Mon 11:30 am", "Closed".
    pub fn text(self, weekday: usize, clock_24h: bool) -> String {
        match self {
            Status::AlwaysOpen => "Open 24 hours".into(),
            Status::OpenUntil(until) => format!("Open until {}", clock(until % DAY, clock_24h)),
            Status::OpensAt { days, minute } => {
                let when = clock(minute, clock_24h);
                match days {
                    0 => format!("Closed · opens {when}"),
                    1 => format!("Closed · opens {when} tomorrow"),
                    _ => {
                        const NAMES: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
                        let day = NAMES[(weekday + usize::from(days)) % 7];
                        format!("Closed · opens {day} {when}")
                    }
                }
            }
            Status::Closed => "Closed".into(),
        }
    }
}

/// "7 am", "9:30 pm", "12 pm", or "07:00" and "21:30" on a 24-hour clock.
fn clock(minute: u16, clock_24h: bool) -> String {
    let (h, m) = (minute / 60 % 24, minute % 60);
    if clock_24h {
        return format!("{h:02}:{m:02}");
    }
    let (h12, half) = match h {
        0 => (12, "am"),
        1..=11 => (h, "am"),
        12 => (12, "pm"),
        _ => (h - 12, "pm"),
    };
    if m == 0 {
        format!("{h12} {half}")
    } else {
        format!("{h12}:{m:02} {half}")
    }
}

/// A rule's days (`None` for a holiday-only rule) and its times.
#[allow(clippy::type_complexity)]
fn rule_parts(rule: &str) -> Option<(Option<Vec<usize>>, Vec<(u16, u16)>)> {
    let (selector, times) = match rule.find(|c: char| c.is_ascii_digit() || c == ' ') {
        // "Mo-Fr 07:00-15:00", "Sa off"
        Some(i) if rule[..i].chars().any(|c| c.is_ascii_alphabetic()) => {
            (Some(rule[..i].trim()), rule[i..].trim())
        }
        // "07:00-15:00": every day.
        _ => (None, rule),
    };
    let days = match selector {
        None => Some((0..7).collect()),
        Some(selector) => days(selector)?,
    };
    Some((days, times_of(times)?))
}

/// Weekdays named by a selector such as "Mo-Fr,Su" or "Sa,PH" (holidays
/// dropped), `None` inside when it names only holidays.
fn days(selector: &str) -> Option<Option<Vec<usize>>> {
    let mut out = Vec::new();
    let mut holidays = false;
    for part in selector.split(',').map(str::trim) {
        if part == "PH" || part == "SH" {
            holidays = true;
            continue;
        }
        let index = |d: &str| WEEKDAYS.iter().position(|w| *w == d);
        match part.split_once('-') {
            Some((from, to)) => {
                let (from, to) = (index(from)?, index(to)?);
                let mut d = from;
                loop {
                    out.push(d);
                    if d == to {
                        break;
                    }
                    d = (d + 1) % 7;
                }
            }
            None => out.push(index(part)?),
        }
    }
    if out.is_empty() {
        return holidays.then_some(None);
    }
    Some(Some(out))
}

/// "off", "closed", or ranges such as "07:00-15:00,17:00-21:00".
fn times_of(text: &str) -> Option<Vec<(u16, u16)>> {
    let text = text.trim();
    if text == "off" || text == "closed" {
        return Some(Vec::new());
    }
    text.split(',')
        .map(|range| {
            let (start, end) = range.trim().split_once('-')?;
            let (start, end) = (minutes(start)?, minutes(end)?);
            if start >= DAY {
                return None;
            }
            // Past midnight: "17:00-02:00".
            let end = if end <= start { end + DAY } else { end };
            Some((start, end))
        })
        .collect()
}

/// "07:30" as 450. "24:00" is allowed, as the end of a day.
fn minutes(text: &str) -> Option<u16> {
    let (h, m) = text.trim().split_once(':')?;
    if h.is_empty() || h.len() > 2 || m.len() != 2 {
        return None;
    }
    let (h, m): (u16, u16) = (h.parse().ok()?, m.parse().ok()?);
    (h <= 24 && m < 60 && (h < 24 || m == 0)).then_some(h * 60 + m)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MON: usize = 0;
    const FRI: usize = 4;
    const SAT: usize = 5;
    const SUN: usize = 6;

    fn at(h: u16, m: u16) -> u16 {
        h * 60 + m
    }

    #[test]
    fn weekdays_and_weekends() {
        let hours = Hours::parse("Mo-Fr 07:00-15:00; Sa 08:00-14:00").unwrap();
        assert_eq!(hours.status(MON, at(9, 0)), Status::OpenUntil(at(15, 0)));
        assert_eq!(
            hours.status(MON, at(6, 0)),
            Status::OpensAt {
                days: 0,
                minute: at(7, 0)
            }
        );
        assert_eq!(
            hours.status(FRI, at(16, 0)),
            Status::OpensAt {
                days: 1,
                minute: at(8, 0)
            }
        );
        // Sunday isn't named, so it's closed; Monday opens at 7.
        assert_eq!(
            hours.status(SAT, at(15, 0)),
            Status::OpensAt {
                days: 2,
                minute: at(7, 0)
            }
        );
        assert!(!hours.status(SUN, at(12, 0)).is_open());
    }

    #[test]
    fn later_rules_win_and_lists_split_the_day() {
        let hours = Hours::parse("Mo-Su 11:30-14:30,17:00-21:00; Tu off").unwrap();
        assert_eq!(hours.status(MON, at(12, 0)), Status::OpenUntil(at(14, 30)));
        assert!(!hours.status(MON, at(15, 0)).is_open());
        assert_eq!(hours.status(MON, at(18, 0)), Status::OpenUntil(at(21, 0)));
        assert!(!hours.status(1, at(12, 0)).is_open(), "closed on Tuesday");
    }

    #[test]
    fn past_midnight_carries_into_the_next_day() {
        let hours = Hours::parse("Fr-Sa 17:00-02:00").unwrap();
        assert_eq!(hours.status(FRI, at(23, 0)), Status::OpenUntil(at(26, 0)));
        // 1 am on Saturday is still Friday night.
        assert_eq!(hours.status(SAT, at(1, 0)), Status::OpenUntil(at(2, 0)));
        assert!(!hours.status(SAT, at(3, 0)).is_open());
        // Wraps from Sunday into Monday.
        let late = Hours::parse("Su 20:00-01:00").unwrap();
        assert_eq!(late.status(MON, at(0, 30)), Status::OpenUntil(at(1, 0)));
    }

    #[test]
    fn around_the_clock() {
        let hours = Hours::parse("24/7").unwrap();
        assert_eq!(hours.status(SUN, at(3, 0)), Status::AlwaysOpen);
        let same = Hours::parse("Mo-Su 00:00-24:00").unwrap();
        assert_eq!(same.status(MON, at(3, 0)), Status::AlwaysOpen);
        // Midnight to midnight on two days runs on.
        let weekend = Hours::parse("Sa-Su 00:00-24:00").unwrap();
        assert_eq!(weekend.status(SAT, at(10, 0)), Status::OpenUntil(at(48, 0)));
    }

    #[test]
    fn holidays_are_skipped_and_odd_values_are_unknown() {
        let hours = Hours::parse("Mo-Fr 08:00-17:00; PH off").unwrap();
        assert!(hours.status(MON, at(9, 0)).is_open());
        let sunday = Hours::parse("Mo-Sa 08:00-17:00; Su,PH 09:00-13:00").unwrap();
        assert_eq!(sunday.status(SUN, at(10, 0)), Status::OpenUntil(at(13, 0)));
        for odd in [
            "",
            "Jan-Mar Mo-Fr 08:00-17:00",
            "Mo-Fr 08:00+",
            "Mo-Fr 08:00-17:00 \"by appointment\"",
            "sunrise-sunset",
            "Mo-Fr 25:00-26:00",
            "PH off",
        ] {
            assert_eq!(Hours::parse(odd), None, "{odd}");
        }
    }

    #[test]
    fn status_text() {
        let hours = Hours::parse("Mo-Fr 07:00-21:30; Sa 11:30-14:00").unwrap();
        assert_eq!(
            hours.status(MON, at(9, 0)).text(MON, false),
            "Open until 9:30 pm"
        );
        assert_eq!(
            hours.status(MON, at(9, 0)).text(MON, true),
            "Open until 21:30"
        );
        assert_eq!(
            hours.status(MON, at(5, 0)).text(MON, false),
            "Closed · opens 7 am"
        );
        assert_eq!(
            hours.status(FRI, at(22, 0)).text(FRI, false),
            "Closed · opens 11:30 am tomorrow"
        );
        assert_eq!(
            hours.status(SAT, at(15, 0)).text(SAT, false),
            "Closed · opens Mon 7 am"
        );
        assert_eq!(
            Hours::parse("24/7")
                .unwrap()
                .status(MON, 0)
                .text(MON, false),
            "Open 24 hours"
        );
        assert_eq!(
            Hours::parse("Fr 18:00-00:00")
                .unwrap()
                .status(FRI, at(19, 0))
                .text(FRI, false),
            "Open until 12 am"
        );
    }
}
