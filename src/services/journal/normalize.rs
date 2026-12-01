//! Pure input normalization and text helpers. No database access here.

use laravel::prelude::Dates;

use super::types::{ACCENTS, MOODS};

/// Returns today's date as `YYYY-MM-DD`.
pub fn today_iso() -> String {
    laravel::now().format("%Y-%m-%d").to_string()
}

/// Normalizes an accent slug to a supported value.
pub fn normalize_accent(raw: Option<&str>) -> String {
    let candidate = raw.unwrap_or("terracotta").trim().to_ascii_lowercase();
    if ACCENTS.contains(&candidate.as_str()) {
        candidate
    } else {
        "terracotta".to_owned()
    }
}

/// Normalizes a mood slug to a supported value or `None`.
pub fn normalize_mood(raw: Option<&str>) -> Option<String> {
    let candidate = raw?.trim().to_ascii_lowercase();
    if candidate.is_empty() {
        return None;
    }
    MOODS.contains(&candidate.as_str()).then_some(candidate)
}

/// Trims optional short text fields, converting blank strings to `None`.
pub fn clean_optional(raw: Option<&str>) -> Option<String> {
    let trimmed = raw?.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_owned())
    }
}

/// Normalizes a comma-separated tag list: strips leading `#`, lowercases, deduplicates,
/// and caps at 8 tags.
pub fn normalize_tags(raw: Option<&str>) -> Option<String> {
    let raw = raw?;
    let mut seen = Vec::new();

    for piece in raw.split(',') {
        let tag = piece
            .trim()
            .trim_start_matches('#')
            .trim()
            .to_ascii_lowercase();
        if tag.is_empty() || tag.chars().count() > 32 {
            continue;
        }
        if !seen.contains(&tag) {
            seen.push(tag);
        }
        if seen.len() >= 8 {
            break;
        }
    }

    if seen.is_empty() {
        None
    } else {
        Some(seen.join(", "))
    }
}

/// Splits stored comma-separated tags into individual labels.
pub fn parse_tags(raw: Option<&str>) -> Vec<String> {
    let Some(raw) = raw else {
        return Vec::new();
    };
    raw.split(',')
        .map(str::trim)
        .filter(|tag| !tag.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Counts words in a journal entry body.
pub fn word_count(body: &str) -> usize {
    body.split_whitespace().count()
}

/// Estimates reading time in minutes (minimum 1 minute for non-empty text).
pub fn reading_minutes(words: usize) -> usize {
    if words == 0 { 0 } else { words.div_ceil(200) }
}

/// Parses `YYYY-MM-DD` into `(day, short_month_code, year)`.
pub(super) fn split_date(iso: &str) -> (String, String, String) {
    let parts: Vec<&str> = iso.split('-').collect();
    if parts.len() == 3 {
        let year = parts[0].to_owned();
        let month = match parts[1] {
            "01" => "JAN",
            "02" => "FEB",
            "03" => "MAR",
            "04" => "APR",
            "05" => "MEI",
            "06" => "JUN",
            "07" => "JUL",
            "08" => "AGU",
            "09" => "SEP",
            "10" => "OKT",
            "11" => "NOV",
            "12" => "DES",
            other => other,
        }
        .to_owned();
        let day = parts[2].to_owned();
        (day, month, year)
    } else {
        (iso.to_owned(), String::new(), String::new())
    }
}

/// Validates and normalizes `entry_date` as `YYYY-MM-DD`, falling back to today when blank.
pub fn normalize_entry_date(raw: Option<&str>) -> String {
    let Some(text) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return today_iso();
    };
    let parts: Vec<&str> = text.split('-').collect();
    let valid = parts.len() == 3
        && parts[0].len() == 4
        && parts[1].len() == 2
        && parts[2].len() == 2
        && parts.iter().all(|p| p.bytes().all(|b| b.is_ascii_digit()));

    if valid { text.to_owned() } else { today_iso() }
}
