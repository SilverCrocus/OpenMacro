//! A small SVG time-series chart: a line with an optional band, dots and
//! bars around zero, with value gridlines and date labels.

use std::collections::BTreeMap;

use chrono::{Datelike, Duration, NaiveDate};
use dioxus::prelude::*;

/// How points are grouped before drawing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Grouping {
    #[default]
    Day,
    /// Averaged per week, dated by its Monday.
    Week,
    /// Averaged per calendar month, dated by its first day.
    Month,
}

impl Grouping {
    pub const ALL: [Grouping; 3] = [Grouping::Day, Grouping::Week, Grouping::Month];

    pub fn label(self) -> &'static str {
        match self {
            Grouping::Day => "Daily",
            Grouping::Week => "Weekly",
            Grouping::Month => "Monthly",
        }
    }

    fn period_start(self, date: NaiveDate) -> NaiveDate {
        match self {
            Grouping::Day => date,
            Grouping::Week => date - Duration::days(date.weekday().num_days_from_monday() as i64),
            Grouping::Month => date.with_day(1).unwrap_or(date),
        }
    }
}

/// Averages points per period, oldest first.
pub fn group(points: &[(NaiveDate, f64)], grouping: Grouping) -> Vec<(NaiveDate, f64)> {
    if grouping == Grouping::Day {
        return points.to_vec();
    }
    let mut sums: BTreeMap<NaiveDate, (f64, u32)> = BTreeMap::new();
    for (date, value) in points {
        let e = sums.entry(grouping.period_start(*date)).or_insert((0.0, 0));
        e.0 += value;
        e.1 += 1;
    }
    sums.into_iter()
        .map(|(d, (sum, n))| (d, sum / n as f64))
        .collect()
}

/// What to draw. Every series is keyed by date; `start..=end` is the x axis.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ChartData {
    pub start: Option<NaiveDate>,
    pub end: Option<NaiveDate>,
    pub line: Vec<(NaiveDate, f64)>,
    /// Lower and upper bound around the line.
    pub band: Vec<(NaiveDate, f64, f64)>,
    pub dots: Vec<(NaiveDate, f64)>,
    /// Drawn from zero; negative values go down.
    pub bars: Vec<(NaiveDate, f64)>,
    /// Draw bars in one colour rather than by sign (above or below zero).
    pub plain_bars: bool,
    /// A dashed line, e.g. a target or a projection.
    pub dashed: Vec<(NaiveDate, f64)>,
    /// A dashed horizontal line across the chart, e.g. a goal.
    pub level: Option<f64>,
    pub decimals: usize,
    pub grouping: Grouping,
}

const WIDTH: f64 = 360.0;
const HEIGHT: f64 = 220.0;
const LEFT: f64 = 48.0;
const RIGHT: f64 = 15.0;
const TOP: f64 = 10.0;
const BOTTOM: f64 = 24.0;

/// Up to about `count` evenly spaced round values covering `min..=max`.
pub fn nice_ticks(min: f64, max: f64, count: usize) -> Vec<f64> {
    let (min, max) = if (max - min).abs() < 1e-9 {
        (min - 1.0, max + 1.0)
    } else {
        (min, max)
    };
    let rough = (max - min) / count.max(1) as f64;
    let magnitude = 10f64.powf(rough.log10().floor());
    let step = [1.0, 2.0, 2.5, 5.0, 10.0]
        .iter()
        .map(|m| m * magnitude)
        .find(|s| *s >= rough)
        .unwrap_or(10.0 * magnitude);
    let first = (min / step).floor() * step;
    // From the first tick at or below `min` to the first at or above `max`.
    (0..20)
        .map(|i| first + i as f64 * step)
        .take_while(|v| *v < max + step - 1e-9)
        .collect()
}

/// Applies the data's grouping to every series.
fn grouped(mut data: ChartData) -> ChartData {
    let g = data.grouping;
    if g == Grouping::Day {
        return data;
    }
    data.line = group(&data.line, g);
    data.dots = group(&data.dots, g);
    data.bars = group(&data.bars, g);
    data.dashed = group(&data.dashed, g);
    let lower: Vec<_> = data.band.iter().map(|b| (b.0, b.1)).collect();
    let upper: Vec<_> = data.band.iter().map(|b| (b.0, b.2)).collect();
    data.band = group(&lower, g)
        .into_iter()
        .zip(group(&upper, g))
        .map(|((d, lo), (_, hi))| (d, lo, hi))
        .collect();
    data.start = data.start.map(|d| g.period_start(d));
    data
}

fn label(value: f64, decimals: usize) -> String {
    let text = format!("{value:.decimals$}");
    if text.starts_with("-0") && text.trim_start_matches(['-', '0', '.']).is_empty() {
        text[1..].to_string()
    } else {
        text
    }
}

/// Integer time coordinates keep every bucket selectable, even when no
/// observations were logged in the middle of a series.
fn distance(start: NaiveDate, date: NaiveDate, by: Grouping) -> i64 {
    let days = (by.period_start(date) - by.period_start(start)).num_days();
    match by {
        Grouping::Day => days,
        Grouping::Week => days / 7,
        Grouping::Month => i64::from(
            (date.year() - start.year()) * 12 + date.month() as i32 - start.month() as i32,
        ),
    }
}

fn period(start: NaiveDate, n: i64, by: Grouping) -> NaiveDate {
    let base = by.period_start(start);
    match by {
        Grouping::Day => base + Duration::days(n),
        Grouping::Week => base + Duration::weeks(n),
        Grouping::Month => base + chrono::Months::new(n as u32),
    }
}

fn period_label(first: NaiveDate, last: NaiveDate, index: i64, by: Grouping) -> String {
    let start = period(first, index, by).max(first);
    let end = (period(first, index + 1, by) - Duration::days(1)).min(last);
    if by == Grouping::Day || start == end {
        return start.format("%a %-d %b %Y").to_string();
    }
    let first_format = if start.month() == end.month() {
        "%-d"
    } else {
        "%-d %b"
    };
    format!("{}–{}", start.format(first_format), end.format("%-d %b %Y"))
}

fn point(points: &[(NaiveDate, f64)], when: NaiveDate) -> Option<f64> {
    points.iter().find_map(|&(d, v)| (d == when).then_some(v))
}

impl ChartData {
    fn reading(&self, when: NaiveDate, class: &str, unit: &str) -> Option<(f64, String)> {
        let text = |v| super::insight::number(v, self.decimals);
        let on_line = point(&self.line, when);
        let dashed = point(&self.dashed, when);
        let main = on_line.or_else(|| point(&self.bars, when)).or(dashed)?;
        let note = match class {
            "exp" => self
                .band
                .iter()
                .find(|b| b.0 == when)
                .map(|(_, lo, hi)| format!("Likely range {}–{} {unit}", text(*lo), text(*hi)))
                .unwrap_or_default(),
            "trend" => point(&self.dots, when).map_or_else(
                || "No weigh-in".to_string(),
                |scale| format!("Scale {} {unit}", text(scale)),
            ),
            "macros" => dashed.map_or(String::new(), |t| format!("Target {} {unit}", text(t))),
            "balance" if main < 0.0 => "Deficit".into(),
            "balance" if main > 0.0 => "Surplus".into(),
            "balance" => "Balanced".into(),
            "goal" if on_line.is_none() => "Projected".into(),
            "goal" => self
                .level
                .map_or(String::new(), |goal| format!("Goal {} {unit}", text(goal))),
            _ => String::new(),
        };
        Some((main, note))
    }
}

#[component]
pub fn Chart(data: ChartData, class: &'static str, unit: &'static str) -> Element {
    let mut state = use_context::<crate::state::AppState>();
    let mut position = use_context::<Signal<super::insight::Positions>>();
    let open = super::navigation::use_open_page();
    // A daily chart can open a diary date. A weekly or monthly average
    // would be misleading as a link to just one day.
    let daily = matches!(class, "macros" | "balance") && data.grouping == Grouping::Day;
    let mut selected = use_signal(|| {
        let day = position.peek().day?;
        let (first, end) = (data.start?, data.end?);
        (daily && (first..=end).contains(&day)).then_some((first, end, data.grouping, day))
    });
    let (Some(first), Some(end)) = (data.start, data.end) else {
        return rsx! { div { class: "chart-empty muted", "Not enough data yet." } };
    };
    let by = data.grouping;
    // At the boundary of a goal projection, the readout describes the
    // observed days of this period only.
    let observed_end = data.line.last().map_or(end, |point| point.0);
    let data = grouped(data);
    let start = by.period_start(first);
    let last_bucket = distance(start, end, by).max(0);
    let latest = data
        .line
        .last()
        .or_else(|| data.bars.last())
        .map_or(start, |p| p.0);
    let when = selected()
        .filter(|(f, l, g, _)| (*f, *l, *g) == (first, end, by))
        .map_or(latest, |(_, _, _, d)| d);
    let index = distance(start, when, by).clamp(0, last_bucket);
    let choose = move |n: i64| {
        selected.set(Some((
            first,
            end,
            by,
            period(start, n.clamp(0, last_bucket), by),
        )));
    };
    let mut previous = choose;
    let mut next = choose;
    let mut slide = choose;
    let period_end = if class == "goal" && when <= observed_end {
        observed_end
    } else {
        end
    };
    let date_title = period_label(first, period_end, index, by);
    let reading = data.reading(when, class, unit);
    let value_text = reading
        .as_ref()
        .map(|(value, _)| super::insight::number(*value, data.decimals));
    let note = reading
        .as_ref()
        .map_or("No data for this period", |(_, n)| n.as_str());
    let narration = value_text.as_deref().map_or_else(
        || format!("{date_title}. {note}"),
        |value| format!("{date_title}. {value} {unit}. {note}"),
    );
    let values = data
        .line
        .iter()
        .map(|p| p.1)
        .chain(data.band.iter().flat_map(|b| [b.1, b.2]))
        .chain(data.dots.iter().map(|p| p.1))
        .chain(data.bars.iter().map(|p| p.1))
        .chain(data.dashed.iter().map(|p| p.1))
        .chain(data.level)
        .chain((!data.bars.is_empty()).then_some(0.0));
    let (min, max) = values.fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| {
        (lo.min(v), hi.max(v))
    });
    if !min.is_finite() {
        return rsx! {
            div { class: "chart-empty muted", "Not enough data yet." }
        };
    }
    let ticks = nice_ticks(min, max, 4);
    let lo = ticks.first().copied().unwrap_or(min).min(min);
    let hi = ticks.last().copied().unwrap_or(max).max(max);
    let plot_w = WIDTH - LEFT - RIGHT;
    let plot_h = HEIGHT - TOP - BOTTOM;
    let x = move |d: NaiveDate| {
        let f = if last_bucket == 0 {
            0.5
        } else {
            distance(start, d, by) as f64 / last_bucket as f64
        };
        LEFT + f * plot_w
    };
    let y = move |v: f64| TOP + (hi - v) / (hi - lo).max(1e-9) * plot_h;

    let line = data
        .line
        .iter()
        .enumerate()
        .map(|(i, (d, v))| {
            format!(
                "{}{:.1},{:.1}",
                if i == 0 { "M" } else { "L" },
                x(*d),
                y(*v)
            )
        })
        .collect::<String>();
    let dashed = data
        .dashed
        .iter()
        .enumerate()
        .map(|(i, (d, v))| {
            format!(
                "{}{:.1},{:.1}",
                if i == 0 { "M" } else { "L" },
                x(*d),
                y(*v)
            )
        })
        .collect::<String>();
    let level = data.level.map(y);
    let band = data
        .band
        .iter()
        .map(|(d, _, upper)| format!("{:.1},{:.1}", x(*d), y(*upper)))
        .chain(
            data.band
                .iter()
                .rev()
                .map(|(d, lower, _)| format!("{:.1},{:.1}", x(*d), y(*lower))),
        )
        .collect::<Vec<_>>()
        .join(" ");
    let bar_w = (plot_w / (last_bucket + 1) as f64 * 0.7).clamp(0.5, 24.0);
    let zero = y(0.0);
    let bars: Vec<(f64, f64, f64, bool, bool)> = data
        .bars
        .iter()
        .map(|(d, v)| {
            let top = y(v.max(0.0));
            let height = (y(v.min(0.0)) - top).max(0.5);
            (x(*d) - bar_w / 2.0, top, height, *v < 0.0, when == *d)
        })
        .collect();
    let ticks_x: &[(i64, &str)] = match last_bucket {
        0 => &[(0, "middle")],
        1 => &[(0, "start"), (1, "end")],
        _ => &[
            (0, "start"),
            (last_bucket / 2, "middle"),
            (last_bucket, "end"),
        ],
    };
    let date_labels: Vec<_> = ticks_x
        .iter()
        .map(|(n, anchor)| {
            let date = period(start, *n, by).max(first);
            let format = match by {
                Grouping::Month => "%b %y",
                _ if (end - first).num_days() >= 365 => "%b %y",
                _ => "%-d %b",
            };
            (x(date), *anchor, date.format(format).to_string())
        })
        .collect();
    let marker = reading.as_ref().map(|(v, _)| y(*v));
    let cursor = x(when);
    let bar_radius = (bar_w / 2.0).min(5.0);
    let decimals = data.decimals;
    let plain_bars = data.plain_bars;

    rsx! {
        div { class: "plot-reading", class: if note == "Surplus" { "surplus" }, aria_live: "polite", aria_atomic: "true",
            div { class: "reading-caption",
                if by != Grouping::Day { "Average · " }
                "{date_title}"
            }
            div { class: "reading-value",
                if let Some(value) = value_text {
                    "{value}" small { "{unit}" }
                } else { "—" }
            }
            if !note.is_empty() { span { class: "reading-note", "{note}" } }
            if last_bucket > 0 {
                div { class: "reading-arrows",
                    button { class: "icon-btn", aria_label: "Previous period", disabled: index==0,
                        onclick: move |_| previous(index-1),
                        super::Icon { name: "left" }
                    }
                    button { class: "icon-btn", aria_label: "Next period", disabled: index==last_bucket,
                        onclick: move |_| next(index+1),
                        super::Icon { name: "right" }
                    }
                }
            }
        }
        div { class: "plot-area",
            svg {
                class: "chart {class}", class: if note == "Surplus" { "surplus" },
                "viewBox": "0 0 {WIDTH} {HEIGHT}",
                role: "img", "aria-label": "{narration}",
                for tick in ticks.iter().copied().filter(|t| *t >= lo && *t <= hi) {
                    g { key: "{tick}",
                        line {
                            class: "chart-grid",
                            x1: "{LEFT}",
                            x2: "{WIDTH - RIGHT}",
                            y1: "{y(tick):.1}",
                            y2: "{y(tick):.1}",
                        }
                        text {
                            class: "chart-label",
                            x: "{LEFT - 6.0}",
                            y: "{y(tick) + 3.5:.1}",
                            "text-anchor": "end",
                            {label(tick, decimals)}
                        }
                    }
                }
                if !data.bars.is_empty() {
                    line {
                        class: "chart-zero",
                        x1: "{LEFT}",
                        x2: "{WIDTH - RIGHT}",
                        y1: "{zero:.1}",
                        y2: "{zero:.1}",
                    }
                }
                if !band.is_empty() {
                    polygon { class: "chart-band", points: "{band}" }
                }
                for (i , (left , top , height , negative , active)) in bars.into_iter().enumerate() {
                    rect {
                        key: "{i}",
                        class: match (plain_bars, negative) {
                            (true, _) => "chart-bar intake",
                            (false, true) => "chart-bar below",
                            (false, false) => "chart-bar above",
                        },
                        x: "{left:.1}",
                        y: "{top:.1}",
                        "data-current": "{active}",
                        width: "{bar_w:.1}",
                        height: "{height:.1}",
                        rx: "{bar_radius}",
                    }
                }
                if let Some(level) = level {
                    line {
                        class: "chart-level",
                        x1: "{LEFT}",
                        x2: "{WIDTH - RIGHT}",
                        y1: "{level:.1}",
                        y2: "{level:.1}",
                    }
                }
                if !dashed.is_empty() {
                    path { class: "chart-dashed", d: "{dashed}" }
                }
                if !line.is_empty() {
                    path { class: "chart-line", d: "{line}" }
                }
                for (i , (d , v)) in data.dots.iter().enumerate() {
                    circle {
                        key: "{i}",
                        class: "chart-dot",
                        cx: "{x(*d):.1}",
                        cy: "{y(*v):.1}",
                        r: "2.5",
                    }
                }
                line {
                    class: "chart-guide",
                    x1: "{cursor}", x2: "{cursor}", y1: "{TOP}", y2: "{HEIGHT-BOTTOM}",
                }
                if let Some(marker) = marker {
                    circle { class: "chart-point", cx: "{cursor}", cy: "{marker}", r: "6" }
                }
                if data.dashed.len() == 1 {
                    circle { class: "chart-target", cx: "{x(data.dashed[0].0)}", cy: "{y(data.dashed[0].1)}", r: "3" }
                }
                for (pos , anchor , date) in date_labels {
                    text {
                        key: "{anchor}",
                        class: "chart-label",
                        x: "{pos:.1}",
                        y: "{HEIGHT - 6.0}",
                        "text-anchor": anchor,
                        "{date}"
                    }
                }
            }
            if last_bucket > 0 {
                input { class: "plot-slider", r#type: "range",
                    aria_label: "Explore chart by date", aria_valuetext: "{narration}",
                    min: "0", max: "{last_bucket}", step: "1", value: "{index}",
                    oninput: move |e| if let Ok(n) = e.value().parse() { slide(n); },
                }
            }
        }
        if daily {
            button { class: "chart-log",
                onclick: move |event| {
                    position.write().day = Some(when);
                    state.selected_date.set(when);
                    open.call((crate::Route::FoodLog {}, event));
                },
                super::Icon { name: "log" }
                "Open food log for " {when.format("%-d %b").to_string()}
                super::Icon { name: "right" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticks_are_round_and_cover_the_range() {
        assert_eq!(
            nice_ticks(2180.0, 2410.0, 4),
            vec![2100.0, 2200.0, 2300.0, 2400.0, 2500.0]
        );
        assert_eq!(
            nice_ticks(69.6, 72.3, 4),
            vec![69.0, 70.0, 71.0, 72.0, 73.0]
        );
        assert_eq!(
            nice_ticks(-620.0, 180.0, 4),
            vec![-800.0, -600.0, -400.0, -200.0, 0.0, 200.0]
        );
        assert_eq!(
            nice_ticks(0.0, 100.0, 4),
            vec![0.0, 25.0, 50.0, 75.0, 100.0]
        );
        // A flat series still gets a range.
        assert!(nice_ticks(70.0, 70.0, 4).len() >= 2);
    }

    #[test]
    fn grouping_averages_per_week_and_month() {
        let d = |m: u32, day: u32| NaiveDate::from_ymd_opt(2026, m, day).unwrap();
        // 12 October 2026 is a Monday.
        let points = [
            (d(10, 12), 1.0),
            (d(10, 14), 3.0),
            (d(10, 19), 10.0),
            (d(11, 2), 20.0),
        ];
        assert_eq!(
            group(&points, Grouping::Week),
            vec![(d(10, 12), 2.0), (d(10, 19), 10.0), (d(11, 2), 20.0)]
        );
        assert_eq!(
            group(&points, Grouping::Month),
            vec![(d(10, 1), 14.0 / 3.0), (d(11, 1), 20.0)]
        );
        assert_eq!(group(&points, Grouping::Day), points.to_vec());
    }

    #[test]
    fn weekly_and_monthly_readouts_clip_partial_buckets_to_selected_dates() {
        let start = NaiveDate::from_ymd_opt(2026, 12, 30).unwrap();
        let end = NaiveDate::from_ymd_opt(2027, 1, 5).unwrap();
        assert_eq!(distance(start, end, Grouping::Month), 1);
        assert_eq!(distance(start, end, Grouping::Week), 1);
        assert_eq!(
            period_label(start, end, 0, Grouping::Month),
            "30–31 Dec 2026"
        );
        assert_eq!(period_label(start, end, 1, Grouping::Month), "1–5 Jan 2027");
        assert_eq!(period_label(start, end, 1, Grouping::Week), "4–5 Jan 2027");
        for by in Grouping::ALL {
            assert_eq!(
                period(start, distance(start, end, by), by),
                by.period_start(end)
            );
        }
    }

    #[test]
    fn readout_distinguishes_a_missing_day_from_a_zero() {
        let d = NaiveDate::from_ymd_opt(2026, 11, 2).unwrap();
        let data = ChartData {
            bars: vec![(d, 0.0), (d + Duration::days(2), 24.0)],
            dashed: vec![(d, 12.0)],
            ..ChartData::default()
        };
        assert_eq!(
            data.reading(d, "macros", "g"),
            Some((0.0, "Target 12 g".into()))
        );
        assert_eq!(data.reading(d + Duration::days(1), "macros", "g"), None);
        let weekly = grouped(ChartData {
            grouping: Grouping::Week,
            ..data
        });
        assert_eq!(
            weekly.reading(d, "balance", "kJ"),
            Some((12.0, "Surplus".into()))
        );
    }

    #[test]
    fn labels_drop_negative_zero() {
        assert_eq!(label(-0.0, 0), "0");
        assert_eq!(label(-0.04, 1), "0.0");
        assert_eq!(label(-250.0, 0), "-250");
        assert_eq!(label(70.5, 1), "70.5");
    }
}
