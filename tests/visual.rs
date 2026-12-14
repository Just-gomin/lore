//! `lore impact`와 `lore why`의 `--html`이 결과를 HTML 한 장으로 쓰는지 확인한다.

mod common;

use std::path::Path;

use common::{git, json, lore_in, repo, stdout};

/// HTML에 넣은 데이터 JSON을 꺼낸다.
fn page_data(html: &str) -> serde_json::Value {
    let start = html
        .find(r#"id="lore-data">"#)
        .expect("데이터 자리가 있어야 한다")
        + r#"id="lore-data">"#.len();
    let end = start + html[start..].find("</script>").unwrap();
    serde_json::from_str(&html[start..end]).expect("데이터는 JSON이어야 한다")
}

fn read(dir: &Path, name: &str) -> String {
    std::fs::read_to_string(dir.join(name)).expect("HTML 파일이 있어야 한다")
}

#[test]
fn impact에_html을_주면_파일을_쓰고_json에_경로를_붙인다() {
    let dir = repo("payment");
    let output = lore_in(
        dir.path(),
        &["impact", "payment-core", "--hop=2", "--html", "impact.html"],
    );
    assert!(output.status.success(), "{}", stdout(&output));
    let report = json(&output);
    assert_eq!(report["html"], "impact.html");
    assert_eq!(report["features"].as_array().unwrap().len(), 3);

    let html = read(dir.path(), "impact.html");
    assert!(html.starts_with("<!doctype html>"));
    let data = page_data(&html);
    assert_eq!(data["view"], "impact");
    assert_eq!(data["report"]["target"]["id"], "payment-core");
    assert_eq!(data["report"]["hop"], 2);
    assert_eq!(data["edge_labels"]["depends_on"], "의존함");
    // 상세 패널에 쓸 결정 본문이 들어 있다.
    let decision = &data["docs"]["ADR-20261105-retry-queue"];
    assert_eq!(decision["kind"], "decision");
    assert!(
        decision["body"]
            .as_str()
            .unwrap()
            .contains("최대 3회까지 다시 시도합니다")
    );
}

#[test]
fn html은_네트워크에서_아무것도_불러오지_않는다() {
    let dir = repo("payment");
    let output = lore_in(dir.path(), &["impact", "payment-core", "--html", "a.html"]);
    assert!(output.status.success(), "{}", stdout(&output));
    let html = read(dir.path(), "a.html");
    for outside in ["<script src", "<link", "@import", "url(http"] {
        assert!(!html.contains(outside), "{outside}가 들어 있다");
    }
}

#[test]
fn why에_html을_주면_깊이와_상관없이_본문과_근거를_담는다() {
    let dir = repo("payment");
    let output = lore_in(
        dir.path(),
        &[
            "why",
            "services/payment/retry/queue.ts",
            "--html",
            "why.html",
        ],
    );
    assert!(output.status.success(), "{}", stdout(&output));
    assert_eq!(json(&output)["html"], "why.html");

    let data = page_data(&read(dir.path(), "why.html"));
    assert_eq!(data["view"], "why");
    assert_eq!(data["report"]["depth"], "index");
    // 결과의 기록에는 본문이 없지만 문서 목록에는 있다.
    assert!(
        data["report"]["features"][0]["decisions"][0]
            .get("body")
            .is_none()
    );
    let decision = &data["docs"]["ADR-20261105-retry-queue"];
    assert!(decision["body"].as_str().unwrap().contains("## 결정"));
    assert_eq!(decision["sources"][0], "SRC-20261103-retry-meeting");
    assert_eq!(decision["date"], "2026-11-05");
    // 근거 소스 노트의 문서도 함께 담는다.
    assert_eq!(data["docs"]["SRC-20261103-retry-meeting"]["kind"], "source");
    assert_eq!(data["docs"]["payment-retry"]["kind"], "feature");
}

#[test]
fn 사람용_출력은_마지막_줄에_html_경로를_적는다() {
    let dir = repo("payment");
    let output = lore_in(
        dir.path(),
        &["why", "payment-retry", "--for-human", "--html", "why.html"],
    );
    assert!(output.status.success());
    assert!(stdout(&output).trim_end().ends_with("HTML  why.html"));
    assert!(dir.path().join("why.html").exists());
}

#[test]
fn html이_없으면_출력에_html이_없다() {
    let dir = repo("payment");
    let report = json(&lore_in(dir.path(), &["impact", "payment-core"]));
    assert!(report.get("html").is_none());
    let report = json(&lore_in(dir.path(), &["why", "payment-retry"]));
    assert!(report.get("html").is_none());
}

#[test]
fn 같은_입력에는_같은_html을_낸다() {
    let dir = repo("payment");
    for name in ["first.html", "second.html"] {
        let output = lore_in(
            dir.path(),
            &["why", "payment-retry", "--depth", "source", "--html", name],
        );
        assert!(output.status.success(), "{}", stdout(&output));
    }
    assert_eq!(
        read(dir.path(), "first.html"),
        read(dir.path(), "second.html")
    );
}

#[test]
fn 본문에_script_닫는_태그가_있어도_html이_깨지지_않는다() {
    let dir = repo("payment");
    let path = dir
        .path()
        .join("docs/decisions/ADR-20261105-retry-queue.md");
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, format!("{text}\n예시: `</script><!--` & 끝\n")).unwrap();
    git(dir.path(), &["commit", "-qam", "script"]);

    let output = lore_in(dir.path(), &["why", "payment-retry", "--html", "why.html"]);
    assert!(output.status.success(), "{}", stdout(&output));
    let html = read(dir.path(), "why.html");
    // 틀에 있는 두 스크립트의 닫는 태그만 남는다.
    assert_eq!(html.matches("</script>").count(), 2);
    let data = page_data(&html);
    assert!(
        data["docs"]["ADR-20261105-retry-queue"]["body"]
            .as_str()
            .unwrap()
            .contains("`</script><!--` & 끝")
    );
}

#[test]
fn html을_쓰지_못하면_io_오류다() {
    let dir = repo("payment");
    let output = lore_in(
        dir.path(),
        &["impact", "payment-core", "--html", "no/such/dir/a.html"],
    );
    assert_eq!(output.status.code(), Some(1));
    let report = json(&output);
    assert_eq!(report["ok"], false);
    assert_eq!(report["error"]["code"], "io");
    assert_eq!(report["error"]["path"], "no/such/dir/a.html");
}
