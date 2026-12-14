//! `examples/shop` 샘플 프로젝트에서 주요 명령이 깨지지 않았는지 확인한다.
//!
//! 사람이 clone한 뒤 바로 시험해 보는 예제라, 검사를 통과하고 README의 명령이 모두 돌아야 한다.

mod common;

use serde_json::Value;
use tempfile::TempDir;

use common::{example, git, json, lore_in, repo_from, stdout};

fn shop() -> TempDir {
    repo_from(&example("shop"))
}

fn feature<'a>(report: &'a Value, id: &str) -> Vec<&'a Value> {
    report["features"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|item| item["id"] == id)
        .collect()
}

#[test]
fn 예제를_빌드해도_커밋한_인덱스가_바뀌지_않는다() {
    let dir = shop();
    let output = lore_in(dir.path(), &["build"]);
    assert!(output.status.success(), "{}", stdout(&output));
    let report = json(&output);
    assert_eq!(report["analysis"]["unresolved"], 0);
    assert_eq!(git(dir.path(), &["status", "--porcelain"]), "");
}

#[test]
fn 예제의_검사에는_실패가_없다() {
    let dir = shop();
    let output = lore_in(dir.path(), &["check"]);
    assert!(output.status.success(), "{}", stdout(&output));
    let report = json(&output);
    assert_eq!(report["ok"], true);
    for check in report["checks"].as_array().unwrap() {
        assert_ne!(check["status"], "fail", "{check}");
    }
}

#[test]
fn 예제의_impact는_3홉까지_퍼지고_추론_의존을_보여준다() {
    let dir = shop();
    let output = lore_in(dir.path(), &["impact", "catalog", "--hop=3"]);
    assert!(output.status.success(), "{}", stdout(&output));
    let report = json(&output);

    let hop = |id: &str| {
        feature(&report, id)
            .iter()
            .map(|item| item["hop"].as_u64().unwrap())
            .min()
    };
    assert_eq!(hop("cart"), Some(1));
    assert_eq!(hop("pricing"), Some(1));
    assert_eq!(hop("checkout"), Some(2));
    assert_eq!(hop("notification"), Some(3));

    // 배송비는 스펙에 의존을 적지 않아 정적 분석으로만 닿는다.
    let shipping = feature(&report, "shipping");
    assert!(!shipping.is_empty());
    assert!(shipping.iter().all(|item| item["evidence"] == "inferred"));

    for group in ["files", "tests", "decisions", "incidents"] {
        assert!(
            !report[group].as_array().unwrap().is_empty(),
            "{group}이 비었다"
        );
    }
}

#[test]
fn 예제의_why는_대체된_결정과_사고가_낳은_결정을_보여준다() {
    let dir = shop();
    let output = lore_in(dir.path(), &["why", "cart"]);
    assert!(output.status.success(), "{}", stdout(&output));
    let report = json(&output);
    let decisions = report["features"][0]["decisions"].as_array().unwrap();
    let old = decisions
        .iter()
        .find(|d| d["id"] == "ADR-20260310-cart-in-session")
        .unwrap();
    assert_eq!(old["superseded_by"], "ADR-20260725-cart-in-db");

    let output = lore_in(
        dir.path(),
        &["why", "INC-20260928-double-order", "--for-human"],
    );
    assert!(output.status.success());
    assert!(stdout(&output).contains("ADR-20261002-order-idempotency"));
}

#[test]
fn 예제에서_두_화면의_html을_쓴다() {
    let dir = shop();
    for (args, view) in [
        (
            vec!["impact", "catalog", "--hop=3", "--html", "impact.html"],
            "impact",
        ),
        (vec!["why", "cart", "--html", "why.html"], "why"),
    ] {
        let output = lore_in(dir.path(), &args);
        assert!(output.status.success(), "{}", stdout(&output));
        let html = std::fs::read_to_string(dir.path().join(format!("{view}.html"))).unwrap();
        assert!(
            html.contains(&format!(r#""view":"{view}""#)),
            "{view} 화면이 아니다"
        );
    }
}

/// README 코드 블록의 `lore …` 줄을 인자로 나눈다. 작은따옴표로 감싼 인자와 줄 끝 주석을 다룬다.
fn readme_commands() -> Vec<Vec<String>> {
    let readme = std::fs::read_to_string(example("shop").join("README.md")).unwrap();
    let mut in_block = false;
    readme
        .lines()
        .filter(|line| {
            if line.starts_with("```") {
                in_block = !in_block;
                return false;
            }
            in_block
        })
        .filter_map(|line| line.strip_prefix("lore "))
        .map(|line| {
            let line = line.split("  #").next().unwrap();
            let mut args = Vec::new();
            let mut quoted = false;
            let mut current = String::new();
            for ch in line.chars() {
                match ch {
                    '\'' => quoted = !quoted,
                    ' ' if !quoted => {
                        if !current.is_empty() {
                            args.push(std::mem::take(&mut current));
                        }
                    }
                    _ => current.push(ch),
                }
            }
            if !current.is_empty() {
                args.push(current);
            }
            args
        })
        .collect()
}

#[test]
fn 예제_readme의_lore_명령은_모두_성공한다() {
    let commands = readme_commands();
    assert!(commands.len() >= 8, "README에서 명령을 찾지 못했다");
    let dir = shop();
    for args in commands {
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let output = lore_in(dir.path(), &args);
        assert!(
            output.status.success(),
            "lore {}: {}",
            args.join(" "),
            stdout(&output)
        );
    }
}
