//! Rolling-window and time-bucket aggregation over transcript usage events.
//!
//! Chart buckets are aligned to the local time zone of the machine running
//! Bar, so the hour/day labels match the user's wall clock.

use crate::model::{TokenBucket, TokenSeries, WindowInfo};
use crate::transcripts::UsageEvent;
use chrono::{DateTime, Duration, Local, NaiveDate, TimeZone, Timelike, Utc};
use std::collections::HashMap;

const SECS_PER_HOUR: i64 = 3600;

/// Sum token usage over the trailing `hours` window ending at `now`.
pub fn rolling(events: &[UsageEvent], now: DateTime<Utc>, hours: i64) -> WindowInfo {
    let since = now - Duration::hours(hours);
    let mut info = WindowInfo::default();
    for event in events {
        if event.at >= since && event.at <= now {
            info.tokens += event.input + event.output + event.cache_creation + event.cache_read;
            info.events += 1;
        }
    }
    info
}

/// Hourly (last 24h) and daily (last 14d) token buckets for charting,
/// aligned to the local time zone of the machine running Bar.
pub fn series(events: &[UsageEvent], now: DateTime<Utc>) -> TokenSeries {
    let now_local = now.with_timezone(&Local);
    TokenSeries {
        hourly: hourly_buckets(events, now_local, 24),
        daily: daily_buckets(events, now_local, 14),
    }
}

fn empty_bucket(label: String, start: i64) -> TokenBucket {
    TokenBucket {
        label,
        start,
        input: 0,
        output: 0,
        cache_creation: 0,
        cache_read: 0,
    }
}

fn add_event(bucket: &mut TokenBucket, event: &UsageEvent) {
    bucket.input += event.input;
    bucket.output += event.output;
    bucket.cache_creation += event.cache_creation;
    bucket.cache_read += event.cache_read;
}

/// Trailing `count` hours, each bucket starting on a local-clock hour.
fn hourly_buckets(
    events: &[UsageEvent],
    now_local: DateTime<Local>,
    count: i64,
) -> Vec<TokenBucket> {
    let current_start = floor_to_hour(now_local);
    let mut out: Vec<TokenBucket> = (0..count)
        .rev()
        .map(|offset| {
            let start = current_start - Duration::hours(offset);
            empty_bucket(start.format("%H:00").to_string(), start.timestamp())
        })
        .collect();

    let Some(first) = out.first().map(|bucket| bucket.start) else {
        return out;
    };
    for event in events {
        let index = (event.at.timestamp() - first) / SECS_PER_HOUR;
        if index < 0 {
            continue;
        }
        if let Some(bucket) = out.get_mut(index as usize) {
            add_event(bucket, event);
        }
    }
    out
}

/// Trailing `count` calendar days, bucketed by the event's local date — so a
/// day boundary is local midnight even across daylight-saving changes.
fn daily_buckets(
    events: &[UsageEvent],
    now_local: DateTime<Local>,
    count: i64,
) -> Vec<TokenBucket> {
    let today = now_local.date_naive();
    let mut slot_of: HashMap<NaiveDate, usize> = HashMap::new();
    let mut out: Vec<TokenBucket> = Vec::with_capacity(count as usize);
    for offset in (0..count).rev() {
        let day = today - Duration::days(offset);
        slot_of.insert(day, out.len());
        out.push(empty_bucket(
            day.format("%m-%d").to_string(),
            start_of_local_day(day),
        ));
    }

    for event in events {
        let date = event.at.with_timezone(&Local).date_naive();
        if let Some(&slot) = slot_of.get(&date) {
            add_event(&mut out[slot], event);
        }
    }
    out
}

fn floor_to_hour<Tz: TimeZone>(dt: DateTime<Tz>) -> DateTime<Tz> {
    dt.with_minute(0)
        .and_then(|t| t.with_second(0))
        .and_then(|t| t.with_nanosecond(0))
        .unwrap_or(dt)
}

/// Unix timestamp of local midnight starting `day`.
fn start_of_local_day(day: NaiveDate) -> i64 {
    let midnight = day
        .and_hms_opt(0, 0, 0)
        .expect("00:00:00 is valid for every date");
    Local
        .from_local_datetime(&midnight)
        .earliest()
        .map(|dt| dt.timestamp())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(at: DateTime<Utc>, input: u64) -> UsageEvent {
        UsageEvent {
            id: None,
            at,
            input,
            output: 0,
            cache_creation: 0,
            cache_read: 0,
        }
    }

    #[test]
    fn rolling_counts_only_events_inside_window() {
        let now = Utc::now();
        let events = vec![
            event(now - Duration::hours(1), 100),
            event(now - Duration::hours(10), 999),
        ];
        let info = rolling(&events, now, 5);
        assert_eq!(info.tokens, 100);
        assert_eq!(info.events, 1);
    }

    #[test]
    fn series_has_expected_bucket_counts() {
        let result = series(&[], Utc::now());
        assert_eq!(result.hourly.len(), 24);
        assert_eq!(result.daily.len(), 14);
    }

    #[test]
    fn recent_event_lands_in_last_hourly_bucket() {
        let now = Utc::now();
        let result = series(&[event(now, 500)], now);
        let last = result.hourly.last().unwrap();
        assert_eq!(last.input, 500);
    }

    #[test]
    fn recent_event_lands_in_last_daily_bucket() {
        let now = Utc::now();
        let result = series(&[event(now, 700)], now);
        let last = result.daily.last().unwrap();
        assert_eq!(last.input, 700);
    }

    #[test]
    fn hourly_labels_follow_the_local_clock() {
        let now = Utc::now();
        let result = series(&[], now);
        let expected = floor_to_hour(now.with_timezone(&Local))
            .format("%H:00")
            .to_string();
        assert_eq!(result.hourly.last().unwrap().label, expected);
    }
}
