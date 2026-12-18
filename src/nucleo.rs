//! Family recipe archive: stories, scans, generations, preservation score.
use crate::json::{escape, fmt_num, get_number};

pub const REFERENCE_YEAR: f64 = 2026.0;

#[derive(Debug, Clone)]
pub struct ArchiveInput {
    pub recipes: f64,
    pub stories: f64,
    pub scans: f64,
    pub generations: f64,
    pub oldest_year: f64,
}

#[derive(Debug, Clone)]
pub struct ArchiveResult {
    pub recipes: f64,
    pub story_share_pct: f64,
    pub scan_share_pct: f64,
    pub missing_stories: f64,
    pub missing_scans: f64,
    pub generations: f64,
    pub oldest_age_years: f64,
    pub archive_score: f64,
    pub warnings: Vec<String>,
}

pub fn demo_input() -> ArchiveInput {
    ArchiveInput { recipes: 64.0, stories: 41.0, scans: 28.0, generations: 4.0, oldest_year: 1962.0 }
}

pub fn parse_input(src: &str) -> Result<ArchiveInput, String> {
    Ok(ArchiveInput {
        recipes: get_number(src, "recipes").ok_or("missing recipes")?,
        stories: get_number(src, "stories").ok_or("missing stories")?,
        scans: get_number(src, "scans").ok_or("missing scans")?,
        generations: get_number(src, "generations").ok_or("missing generations")?,
        oldest_year: get_number(src, "oldest_year").ok_or("missing oldest_year")?,
    })
}

fn round1(v: f64) -> f64 { (v * 10.0).round() / 10.0 }

fn check_int(name: &str, v: f64, lo: f64, hi: f64) -> Result<(), String> {
    if v.fract() != 0.0 || v < lo || v > hi {
        return Err(format!("{} must be an integer in [{}, {}]", name, lo, hi));
    }
    Ok(())
}

pub fn plan_archive(input: &ArchiveInput) -> Result<ArchiveResult, String> {
    check_int("recipes", input.recipes, 1.0, 100000.0)?;
    check_int("stories", input.stories, 0.0, 100000.0)?;
    check_int("scans", input.scans, 0.0, 100000.0)?;
    check_int("generations", input.generations, 1.0, 20.0)?;
    check_int("oldest_year", input.oldest_year, 1800.0, REFERENCE_YEAR)?;
    if input.stories > input.recipes {
        return Err("stories cannot exceed recipes".into());
    }
    if input.scans > input.recipes {
        return Err("scans cannot exceed recipes".into());
    }
    let story_share = 100.0 * input.stories / input.recipes;
    let scan_share = 100.0 * input.scans / input.recipes;
    let age = REFERENCE_YEAR - input.oldest_year;
    let score = round1(0.45 * story_share + 0.35 * scan_share
        + 0.20 * (input.generations / 5.0).min(1.0) * 100.0);
    let mut warnings: Vec<String> = Vec::new();
    if input.stories < input.recipes { warnings.push("missing_stories".into()); }
    if input.scans < input.recipes { warnings.push("missing_scans".into()); }
    if age > 50.0 { warnings.push("fragile_oldest".into()); }
    if input.generations < 2.0 { warnings.push("single_generation".into()); }
    Ok(ArchiveResult {
        recipes: input.recipes,
        story_share_pct: round1(story_share),
        scan_share_pct: round1(scan_share),
        missing_stories: input.recipes - input.stories,
        missing_scans: input.recipes - input.scans,
        generations: input.generations,
        oldest_age_years: age,
        archive_score: score,
        warnings,
    })
}

pub fn result_json(r: &ArchiveResult) -> String {
    let warnings: Vec<String> = r.warnings.iter().map(|w| format!("\"{}\"", escape(w))).collect();
    format!(
        "{{\"recipes\":{},\"story_share_pct\":{},\"scan_share_pct\":{},\"missing_stories\":{},\"missing_scans\":{},\"generations\":{},\"oldest_age_years\":{},\"archive_score\":{},\"warnings\":[{}]}}",
        fmt_num(r.recipes), fmt_num(r.story_share_pct), fmt_num(r.scan_share_pct),
        fmt_num(r.missing_stories), fmt_num(r.missing_scans), fmt_num(r.generations),
        fmt_num(r.oldest_age_years), fmt_num(r.archive_score), warnings.join(","))
}

pub fn result_json_pretty(r: &ArchiveResult) -> String {
    let warnings: Vec<String> = r.warnings.iter().map(|w| format!("\"{}\"", escape(w))).collect();
    format!(
        "{{\n  \"recipes\": {},\n  \"story_share_pct\": {},\n  \"scan_share_pct\": {},\n  \"missing_stories\": {},\n  \"missing_scans\": {},\n  \"generations\": {},\n  \"oldest_age_years\": {},\n  \"archive_score\": {},\n  \"warnings\": [{}]\n}}",
        fmt_num(r.recipes), fmt_num(r.story_share_pct), fmt_num(r.scan_share_pct),
        fmt_num(r.missing_stories), fmt_num(r.missing_scans), fmt_num(r.generations),
        fmt_num(r.oldest_age_years), fmt_num(r.archive_score),
        if warnings.is_empty() { String::new() } else { format!("\n    {}\n  ", warnings.join(",\n    ")) })
}
