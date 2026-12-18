use ara1987::grafico::grafico_svg;
use ara1987::nucleo::{demo_input, parse_input, plan_archive, ArchiveInput};
use ara1987::web::PAGE;
use std::io::{BufRead, BufReader, Read, Write};

fn input(recipes: f64, stories: f64, scans: f64, generations: f64, oldest_year: f64) -> ArchiveInput {
    ArchiveInput { recipes, stories, scans, generations, oldest_year }
}

#[test]
fn demo_tin() {
    let r = plan_archive(&demo_input()).unwrap();
    assert_eq!(r.story_share_pct, 64.1);
    assert_eq!(r.scan_share_pct, 43.8);
    assert_eq!(r.missing_stories, 23.0);
    assert_eq!(r.missing_scans, 36.0);
    assert_eq!(r.oldest_age_years, 64.0);
    assert_eq!(r.archive_score, 60.1);
    assert!(r.warnings.iter().any(|w| w == "fragile_oldest"));
}

#[test]
fn complete_archive_scores_high() {
    let r = plan_archive(&input(20.0, 20.0, 20.0, 5.0, 2010.0)).unwrap();
    assert_eq!(r.archive_score, 100.0);
    assert!(r.warnings.is_empty());
    let young = plan_archive(&input(5.0, 1.0, 0.0, 1.0, 2020.0)).unwrap();
    assert!(young.warnings.iter().any(|w| w == "single_generation"));
}

#[test]
fn validation_and_parse() {
    assert!(plan_archive(&input(5.0, 9.0, 0.0, 2.0, 1990.0)).is_err());
    assert!(plan_archive(&input(0.0, 0.0, 0.0, 2.0, 1990.0)).is_err());
    assert!(plan_archive(&input(5.0, 1.0, 0.0, 2.0, 1700.0)).is_err());
    let parsed = parse_input("{\"recipes\": 10, \"stories\": 10, \"scans\": 5, \"generations\": 3, \"oldest_year\": 1980}").unwrap();
    assert_eq!(plan_archive(&parsed).unwrap().scan_share_pct, 50.0);
}

#[test]
fn grafico_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("<svg"));
}

fn i18n_keys(segment: &str) -> Vec<String> {
    let mut keys = Vec::new();
    let bytes: Vec<char> = segment.chars().collect();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == '"' {
            let mut j = i + 1;
            let mut s = String::new();
            while j < bytes.len() && bytes[j] != '"' {
                if bytes[j] == '\\' { j += 1; }
                if j < bytes.len() { s.push(bytes[j]); j += 1; }
            }
            let mut k = j + 1;
            while k < bytes.len() && bytes[k] == ' ' { k += 1; }
            if k < bytes.len() && bytes[k] == ':' { keys.push(s); }
            i = j + 1;
        } else {
            i += 1;
        }
    }
    keys
}

#[test]
fn page_i18n_parity() {
    let raw = PAGE.split("var I18N=").nth(1).unwrap().split(";\nvar FIELDS").next().unwrap();
    let en = raw.split("\"en\": {").nth(1).unwrap().split("}, \"pt\"").next().unwrap();
    let pt = raw.split("\"pt\": {").nth(1).unwrap().split("}, \"es\"").next().unwrap();
    let es = raw.split("\"es\": {").nth(1).unwrap().split("}}").next().unwrap();
    let (mut a, mut b, mut c) = (i18n_keys(en), i18n_keys(pt), i18n_keys(es));
    a.sort(); b.sort(); c.sort();
    assert_eq!(a, b);
    assert_eq!(a, c);
    assert!(PAGE.contains("localStorage"));
    for lab in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\""] {
        assert!(PAGE.contains(lab), "{}", lab);
    }
}

#[test]
fn readmes_link_each_other() {
    let root = env!("CARGO_MANIFEST_DIR");
    for name in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(format!("{}/{}", root, name)).unwrap();
        for other in ["README.md", "README.pt-BR.md", "README.es.md"] {
            assert!(text.contains(other), "{} -> {}", name, other);
        }
    }
}

#[test]
fn server_health_and_demo() {
    let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_ara1987"))
        .arg("serve")
        .env("ARA_PORT", "0")
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let stdout = child.stdout.take().unwrap();
    let mut line = String::new();
    BufReader::new(stdout).read_line(&mut line).unwrap();
    let port: u16 = line.trim().rsplit(':').next().unwrap().parse().unwrap();
    let get = |path: &str| -> String {
        let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        write!(s, "GET {} HTTP/1.1\r\nHost: localhost\r\n\r\n", path).unwrap();
        let mut out = String::new();
        s.read_to_string(&mut out).unwrap();
        out
    };
    let health = get("/api/health");
    let demo = get("/api/demo");
    let _ = child.kill();
    assert!(health.contains("\"ok\":true"), "{}", health);
    assert!(health.contains("\"agente\":\"ara1987\""), "{}", health);
    assert!(demo.contains("\"archive_score\":60.1"), "{}", demo);
}
