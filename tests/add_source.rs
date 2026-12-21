//! `lore add source`가 등급 규칙대로 소스 노트를 만들고 갱신하는 과정을 확인한다.
//!
//! 고정 예제 설정의 채널: `github`(일반), `kakaotalk`(민감), `hr`(제외).

mod common;

use std::path::Path;

use common::{enable_origins, git, json, lore_in, lore_with_input, repo, set_origins_dir, stdout};
use serde_json::{Value, json};

fn input(channel: &str, origin_version: &str) -> String {
    json!({
        "title": "재시도 횟수 상향 요청",
        "slug": "retry-count",
        "kind": "discussion",
        "channel": channel,
        "origin": "https://example.com/threads/retry-count",
        "origin_version": origin_version,
        "occurred_at": "2026-11-10",
        "body": "- 야간 정산 시간대에 3회 재시도로는 실패가 남는다고 알림\n- 5회까지 늘려 달라고 요청\n"
    })
    .to_string()
}

fn add(dir: &Path, input: &str, date: &str) -> Value {
    let output = lore_with_input(dir, &["add", "source", "--date", date], input);
    json(&output)
}

fn read(dir: &Path, path: &str) -> String {
    std::fs::read_to_string(dir.join(path)).unwrap()
}

const PATH: &str = "docs/sources/SRC-20261110-retry-count.md";

#[test]
fn 일반_채널은_본문까지_남긴다() {
    let dir = repo("payment");
    let report = add(
        dir.path(),
        &input("github", "2026-11-10T14:02:00+09:00"),
        "2026-11-11",
    );
    assert_eq!(
        report,
        json!({
            "ok": true, "id": "SRC-20261110-retry-count", "path": PATH,
            "sensitivity": "normal", "change": "created"
        })
    );
    assert_eq!(
        read(dir.path(), PATH),
        "---
id: SRC-20261110-retry-count
title: 재시도 횟수 상향 요청
kind: discussion # discussion | client-doc | evidence | reference
channel: github
origin: https://example.com/threads/retry-count
origin_version: 2026-11-10T14:02:00+09:00
extracted_at: 2026-11-11
sensitivity: normal # normal | sensitive
---

- 야간 정산 시간대에 3회 재시도로는 실패가 남는다고 알림
- 5회까지 늘려 달라고 요청
"
    );
    assert!(lore_in(dir.path(), &["build"]).status.success());
}

#[test]
fn 민감_채널과_설정에_없는_채널은_머리말만_남긴다() {
    for channel in ["kakaotalk", "slack"] {
        let dir = repo("payment");
        let report = add(dir.path(), &input(channel, "v1"), "2026-11-11");
        assert_eq!(report["sensitivity"], "sensitive", "{channel}");
        let text = read(dir.path(), PATH);
        assert!(
            text.ends_with("sensitivity: sensitive # normal | sensitive\n---\n"),
            "{text}"
        );
        assert!(lore_in(dir.path(), &["build"]).status.success());
    }
}

#[test]
fn 제외_채널은_거부하고_파일을_만들지_않는다() {
    let dir = repo("payment");
    let output = lore_with_input(dir.path(), &["add", "source"], &input("hr", "v1"));
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        json(&output)["error"],
        json!({"code": "excluded_channel", "channel": "hr"})
    );
    assert!(!dir.path().join(PATH).exists());
}

#[test]
fn 같은_원본은_판이_같으면_그대로_두고_다르면_갱신한다() {
    let dir = repo("payment");
    add(dir.path(), &input("github", "v1"), "2026-11-11");

    let same = add(dir.path(), &input("github", "v1"), "2026-11-20");
    assert_eq!(same["change"], "unchanged");
    assert!(read(dir.path(), PATH).contains("extracted_at: 2026-11-11\n"));

    // 슬러그와 날짜가 달라도 같은 원본이면 처음의 ID와 파일을 쓴다.
    let mut newer: Value = serde_json::from_str(&input("github", "v2")).unwrap();
    newer["slug"] = json!("retry-count-2");
    newer["occurred_at"] = json!("2026-11-12");
    let updated = add(dir.path(), &newer.to_string(), "2026-11-20");
    assert_eq!(updated["change"], "updated");
    assert_eq!(updated["id"], "SRC-20261110-retry-count");
    let text = read(dir.path(), PATH);
    assert!(text.contains("origin_version: v2\n"));
    assert!(text.contains("extracted_at: 2026-11-20\n"));
}

#[test]
fn 등급이_민감으로_바뀌면_판이_같아도_본문을_지운다() {
    let dir = repo("payment");
    add(dir.path(), &input("github", "v1"), "2026-11-11");
    let report = add(dir.path(), &input("kakaotalk", "v1"), "2026-11-12");
    assert_eq!(report["change"], "updated");
    assert!(!read(dir.path(), PATH).contains("야간 정산"));
}

#[test]
fn 원본은_다른데_아이디가_겹치면_id_exists다() {
    let dir = repo("payment");
    add(dir.path(), &input("github", "v1"), "2026-11-11");
    let mut other: Value = serde_json::from_str(&input("github", "v1")).unwrap();
    other["origin"] = json!("https://example.com/threads/other");
    let output = lore_with_input(dir.path(), &["add", "source"], &other.to_string());
    assert_eq!(json(&output)["error"]["code"], "id_exists");
}

#[test]
fn from으로_현재_폴더_기준의_파일을_읽는다() {
    let dir = repo("payment");
    let sub = dir.path().join("services");
    std::fs::write(sub.join("input.json"), input("github", "v1")).unwrap();
    let output = lore_in(
        &sub,
        &["add", "source", "--from", "input.json", "--for-human"],
    );
    assert!(output.status.success());
    assert!(stdout(&output).starts_with("lore add source: SRC-20261110-retry-count (만듦)"));
}

#[test]
fn 잘못된_입력은_항목마다_문제를_낸다() {
    let dir = repo("payment");
    let output = lore_with_input(dir.path(), &["add", "source"], r#"{"title": "제목"}"#);
    assert_eq!(output.status.code(), Some(1));
    let report = json(&output);
    assert_eq!(report["error"]["code"], "invalid_input");
    assert_eq!(report["error"]["problems"][0]["path"], "-");
    assert_eq!(report["error"]["problems"].as_array().unwrap().len(), 6);
}

const BOARD: &str = "# 화이트보드\n\n- 재시도 3회 → 5회\n";
/// 원문을 둔 노트의 `origin`. 기기마다 다른 경로 대신 원문 폴더 안의 파일 이름만 적는다.
const ORIGIN: &str = "local:SRC-20261110-retry-count.md";
const ORIGIN_NAME: &str = "SRC-20261110-retry-count.md";

fn attach_input(channel: &str) -> Value {
    json!({
        "title": "재시도 횟수 상향 요청",
        "slug": "retry-count",
        "kind": "discussion",
        "channel": channel,
        "origin_file": "https://drive.google.com/file/d/board",
        "origin_file_version": "0f3a",
        "occurred_at": "2026-11-10",
        "body": "- 5회까지 늘려 달라고 요청\n"
    })
}

/// 원문 파일을 쓰고 `lore add source --attach`를 실행한다. `file`은 프로젝트 홈 기준이거나 절대 경로다.
fn attach(dir: &Path, input: &Value, file: &str, text: &[u8]) -> std::process::Output {
    std::fs::write(dir.join(file), text).unwrap();
    lore_with_input(
        dir,
        &["add", "source", "--attach", file, "--date", "2026-11-11"],
        &input.to_string(),
    )
}

fn problem_code(output: &std::process::Output) -> Value {
    assert_eq!(output.status.code(), Some(1));
    let report = json(output);
    assert_eq!(report["error"]["code"], "invalid_input", "{report}");
    report["error"]["problems"][0]["code"].clone()
}

/// 원문 폴더 안 파일의 경로를 출력과 같은 꼴의 문자열로.
fn shown(origins: &Path, name: &str) -> String {
    origins.join(name).display().to_string()
}

#[test]
fn 원문을_붙이면_레포_밖_원문_폴더에_두고_origin은_local로_가리킨다() {
    let dir = repo("payment");
    let origins = enable_origins(dir.path());
    let output = attach(
        dir.path(),
        &attach_input("github"),
        "board.md",
        BOARD.as_bytes(),
    );
    let hash = lore::source::sha256_hex(BOARD.as_bytes());
    assert_eq!(
        json(&output),
        json!({
            "ok": true, "id": "SRC-20261110-retry-count", "path": PATH,
            "sensitivity": "normal", "change": "created",
            "attached": shown(origins.path(), ORIGIN_NAME)
        })
    );
    assert_eq!(
        std::fs::read_to_string(origins.path().join(ORIGIN_NAME)).unwrap(),
        BOARD
    );
    assert_eq!(
        read(dir.path(), PATH),
        format!(
            "---
id: SRC-20261110-retry-count
title: 재시도 횟수 상향 요청
kind: discussion # discussion | client-doc | evidence | reference
channel: github
origin: {ORIGIN}
origin_version: {hash}
origin_file: https://drive.google.com/file/d/board
origin_file_version: 0f3a
extracted_at: 2026-11-11
sensitivity: normal # normal | sensitive
---

- 5회까지 늘려 달라고 요청
"
        )
    );
    // 레포에는 소스 노트와 넘긴 파일 말고 아무것도 생기지 않는다.
    let status = git(
        dir.path(),
        &["status", "--porcelain", "--untracked-files=all"],
    );
    assert_eq!(
        status,
        format!(" M lore.config.yaml\n?? board.md\n?? {PATH}\n"),
        "레포에는 원문을 두지 않는다"
    );
    assert!(lore_in(dir.path(), &["build"]).status.success());
}

#[test]
fn 원문_폴더가_아직_없으면_만든다() {
    let dir = repo("payment");
    let base = tempfile::TempDir::new().unwrap();
    let nested = base.path().join("lore-origins/payment");
    set_origins_dir(dir.path(), &nested.display().to_string());
    let output = attach(
        dir.path(),
        &attach_input("github"),
        "board.md",
        BOARD.as_bytes(),
    );
    assert_eq!(json(&output)["change"], "created");
    assert!(nested.join(ORIGIN_NAME).is_file());
}

#[test]
fn 같은_원문을_다시_붙이면_그대로_두고_원문이_바뀌면_둘_다_갱신한다() {
    let dir = repo("payment");
    let origins = enable_origins(dir.path());
    let input = attach_input("github");
    let name = "SRC-20261110-retry-count.txt";
    let kept = origins.path().join(name);
    let first = json(&attach(dir.path(), &input, "board.txt", BOARD.as_bytes()));
    assert_eq!(first["attached"], shown(origins.path(), name));
    assert!(read(dir.path(), PATH).contains(&format!("origin: local:{name}\n")));

    let same = json(&attach(dir.path(), &input, "board.txt", BOARD.as_bytes()));
    assert_eq!(same["change"], "unchanged");

    // 원문 폴더의 원문이 지워졌으면 노트가 같아도 다시 둔다.
    std::fs::remove_file(&kept).unwrap();
    let restored = json(&attach(dir.path(), &input, "board.txt", BOARD.as_bytes()));
    assert_eq!(restored["change"], "updated");
    assert_eq!(std::fs::read_to_string(&kept).unwrap(), BOARD);

    // 원문 폴더의 원문을 고쳐 그 파일을 그대로 다시 넘겨도 된다.
    let edited = format!("{BOARD}- 간격은 그대로\n");
    let kept_name = kept.display().to_string();
    let updated = json(&attach(dir.path(), &input, &kept_name, edited.as_bytes()));
    assert_eq!(updated["change"], "updated");
    assert_eq!(updated["id"], "SRC-20261110-retry-count");
    assert_eq!(std::fs::read_to_string(&kept).unwrap(), edited);
    let hash = lore::source::sha256_hex(edited.as_bytes());
    assert!(read(dir.path(), PATH).contains(&format!("origin_version: {hash}\n")));

    // 원래 파일의 링크만 바뀌어도 노트를 갱신한다.
    let mut moved = input.clone();
    moved["origin_file"] = json!("https://drive.google.com/file/d/board-2");
    let relinked = json(&attach(dir.path(), &moved, &kept_name, edited.as_bytes()));
    assert_eq!(relinked["change"], "updated");
    assert!(
        read(dir.path(), PATH).contains("origin_file: https://drive.google.com/file/d/board-2\n")
    );

    // 확장자를 바꿔 붙이면 같은 노트를 갱신하고 옛 원문을 지운다.
    let report = json(&attach(dir.path(), &moved, "board.md", BOARD.as_bytes()));
    assert_eq!(report["change"], "updated");
    assert_eq!(report["removed"], kept_name);
    assert!(!kept.exists());
    assert!(origins.path().join(ORIGIN_NAME).is_file());
    assert!(read(dir.path(), PATH).contains(&format!("origin: {ORIGIN}\n")));
}

#[test]
fn 원래_파일이_따로_없으면_origin_file_없이_원문만_둔다() {
    let dir = repo("payment");
    let origins = enable_origins(dir.path());
    let mut input = attach_input("github");
    let map = input.as_object_mut().unwrap();
    map.remove("origin_file");
    map.remove("origin_file_version");
    let report = json(&attach(dir.path(), &input, "memo.MD", BOARD.as_bytes()));
    assert_eq!(report["attached"], shown(origins.path(), ORIGIN_NAME));
    assert!(!read(dir.path(), PATH).contains("origin_file"));
}

#[test]
fn 일반_등급이면서_originals_local을_켠_채널만_원문을_받는다() {
    // kakaotalk은 민감 등급에 originals: local을 켰고, slack은 설정에 없다.
    for channel in ["kakaotalk", "slack"] {
        let dir = repo("payment");
        let origins = enable_origins(dir.path());
        let output = attach(
            dir.path(),
            &attach_input(channel),
            "board.md",
            BOARD.as_bytes(),
        );
        assert_eq!(problem_code(&output), "attach_not_allowed", "{channel}");
        assert!(!dir.path().join(PATH).exists());
        assert!(!origins.path().join(ORIGIN_NAME).exists());
    }

    let dir = repo("payment");
    let origins = enable_origins(dir.path());
    let output = attach(
        dir.path(),
        &attach_input("hr"),
        "board.md",
        BOARD.as_bytes(),
    );
    assert_eq!(json(&output)["error"]["code"], "excluded_channel");
    assert!(!origins.path().join(ORIGIN_NAME).exists());

    // 일반 등급이어도 originals: local이 없으면 받지 않는다.
    let dir = repo("payment");
    let _origins = enable_origins(dir.path());
    let config = dir.path().join("lore.config.yaml");
    let text = read(dir.path(), "lore.config.yaml");
    std::fs::write(&config, text.replacen("    originals: local\n", "", 1)).unwrap();
    let output = attach(
        dir.path(),
        &attach_input("github"),
        "board.md",
        BOARD.as_bytes(),
    );
    assert_eq!(problem_code(&output), "attach_not_allowed");
}

#[test]
fn 원문_폴더가_설정에_없으면_원문을_받지_않고_지금처럼_동작한다() {
    let dir = repo("payment");
    let output = attach(
        dir.path(),
        &attach_input("github"),
        "board.md",
        BOARD.as_bytes(),
    );
    assert_eq!(problem_code(&output), "origins_dir_missing");
    assert!(!dir.path().join(PATH).exists());
    // --attach 없이는 원본 링크를 origin으로 받는다.
    let report = add(dir.path(), &input("github", "v1"), "2026-11-11");
    assert_eq!(report["change"], "created");
    assert!(report.get("attached").is_none());
}

#[test]
fn 텍스트가_아니거나_상한을_넘는_원문은_거부한다() {
    let dir = repo("payment");
    let origins = enable_origins(dir.path());
    let input = attach_input("github");
    for (file, text, code) in [
        ("board.png", BOARD.as_bytes(), "attach_unsupported"),
        ("board.pdf", BOARD.as_bytes(), "attach_unsupported"),
        ("board", BOARD.as_bytes(), "attach_unsupported"),
        ("board.md", &[0xff, 0xfe, 0x00][..], "attach_not_text"),
        ("big.txt", "가".repeat(67).as_bytes(), "attach_too_large"),
    ] {
        let output = attach(dir.path(), &input, file, text);
        assert_eq!(problem_code(&output), code, "{file}");
        assert_eq!(json(&output)["error"]["problems"][0]["path"], file);
    }
    assert!(!dir.path().join(PATH).exists());
    assert_eq!(std::fs::read_dir(origins.path()).unwrap().count(), 0);
    // 상한(200바이트)과 같은 크기는 받는다.
    let output = attach(dir.path(), &input, "edge.txt", "a".repeat(200).as_bytes());
    assert_eq!(json(&output)["change"], "created");

    let output = lore_with_input(
        dir.path(),
        &["add", "source", "--attach", "none.md"],
        &input.to_string(),
    );
    assert_eq!(json(&output)["error"]["code"], "io");
}

#[test]
fn 원문을_붙일_때_origin을_넘기거나_붙이지_않고_origin_file을_넘기면_거부한다() {
    let dir = repo("payment");
    let _origins = enable_origins(dir.path());
    let mut with_origin = attach_input("github");
    with_origin["origin"] = json!("https://example.com/threads/retry-count");
    let output = attach(dir.path(), &with_origin, "board.md", BOARD.as_bytes());
    assert_eq!(problem_code(&output), "unexpected_field");

    let mut without_attach: Value = serde_json::from_str(&input("github", "v1")).unwrap();
    without_attach["origin_file"] = json!("https://drive.google.com/file/d/board");
    let output = lore_with_input(dir.path(), &["add", "source"], &without_attach.to_string());
    assert_eq!(problem_code(&output), "unexpected_field");
    assert!(!dir.path().join(PATH).exists());
}

const LINK: &str = "https://example.com/threads/retry-count";

#[test]
fn 링크_노트에_원문을_붙이면_그_노트를_갱신하고_옛_링크는_origin_file이_된다() {
    let dir = repo("payment");
    let origins = enable_origins(dir.path());
    add(dir.path(), &input("github", "v1"), "2026-11-11");

    // 슬러그와 날짜가 달라도 origin_file이 옛 링크면 처음의 ID와 파일을 쓴다.
    let mut moved = attach_input("github");
    moved["slug"] = json!("retry-count-2");
    moved["occurred_at"] = json!("2026-11-12");
    moved["origin_file"] = json!(LINK);
    let report = json(&attach(dir.path(), &moved, "board.md", BOARD.as_bytes()));
    assert_eq!(report["change"], "updated");
    assert_eq!(report["id"], "SRC-20261110-retry-count");
    assert_eq!(report["path"], PATH);
    assert_eq!(report["attached"], shown(origins.path(), ORIGIN_NAME));
    let text = read(dir.path(), PATH);
    assert!(text.contains(&format!("origin: {ORIGIN}\n")), "{text}");
    assert!(text.contains(&format!("origin_file: {LINK}\n")), "{text}");
    assert!(
        !dir.path()
            .join("docs/sources/SRC-20261112-retry-count-2.md")
            .exists()
    );
    assert!(lore_in(dir.path(), &["build"]).status.success());
}

#[test]
fn 링크_노트와_아이디가_겹치면_옛_링크를_origin_file로_넣으라고_알린다() {
    let dir = repo("payment");
    let origins = enable_origins(dir.path());
    add(dir.path(), &input("github", "v1"), "2026-11-11");
    let output = attach(
        dir.path(),
        &attach_input("github"),
        "board.md",
        BOARD.as_bytes(),
    );
    let error = &json(&output)["error"];
    assert_eq!(error["code"], "id_exists");
    let hint = error["hint"].as_str().unwrap();
    assert!(
        hint.contains("origin_file") && hint.contains(LINK),
        "{hint}"
    );
    assert!(!origins.path().join(ORIGIN_NAME).exists());

    // --attach 없이 겹치면 안내가 없다.
    let mut other: Value = serde_json::from_str(&input("github", "v1")).unwrap();
    other["origin"] = json!("https://example.com/threads/other");
    let output = lore_with_input(dir.path(), &["add", "source"], &other.to_string());
    assert!(json(&output)["error"].get("hint").is_none());
}

#[test]
fn 원문을_두던_노트를_외부_링크로_다시_넣으면_링크_노트로_되돌리고_원문을_지운다() {
    for (channel, body_kept) in [("github", true), ("kakaotalk", false)] {
        let dir = repo("payment");
        let origins = enable_origins(dir.path());
        let kept = origins.path().join(ORIGIN_NAME);
        let mut attached = attach_input("github");
        attached["origin_file"] = json!(LINK);
        attach(dir.path(), &attached, "board.md", BOARD.as_bytes());
        assert!(kept.exists());

        // 채널의 등급이 바뀐 것처럼 다른 채널로 넣는다. 슬러그가 달라도 같은 노트다.
        let mut back: Value = serde_json::from_str(&input(channel, "v2")).unwrap();
        back["slug"] = json!("other-slug");
        let report = add(dir.path(), &back.to_string(), "2026-11-20");
        assert_eq!(report["change"], "updated", "{channel}");
        assert_eq!(report["id"], "SRC-20261110-retry-count");
        assert_eq!(report["removed"], kept.display().to_string());
        assert!(report.get("attached").is_none());
        assert!(!kept.exists());
        let text = read(dir.path(), PATH);
        assert!(
            text.contains(&format!(
                "channel: {channel}\norigin: {LINK}\norigin_version: v2\n"
            )),
            "{text}"
        );
        assert!(!text.contains("origin_file"), "{text}");
        assert_eq!(text.contains("야간 정산"), body_kept, "{text}");
        assert!(lore_in(dir.path(), &["build"]).status.success());

        // 다시 넣으면 그대로다.
        let again = add(dir.path(), &back.to_string(), "2026-11-21");
        assert_eq!(again["change"], "unchanged");
        assert!(again.get("removed").is_none());
    }
}

#[test]
fn 다른_기기에서_되돌리면_원문_파일이_없어도_노트를_되돌린다() {
    let dir = repo("payment");
    let origins = enable_origins(dir.path());
    let mut attached = attach_input("github");
    attached["origin_file"] = json!(LINK);
    attach(dir.path(), &attached, "board.md", BOARD.as_bytes());
    // 원문이 이 기기에 없는 것처럼 지운다.
    std::fs::remove_file(origins.path().join(ORIGIN_NAME)).unwrap();

    let report = add(dir.path(), &input("kakaotalk", "v2"), "2026-11-20");
    assert_eq!(report["change"], "updated");
    assert!(report.get("removed").is_none());
    assert!(read(dir.path(), PATH).contains(&format!("origin: {LINK}\n")));
}

#[test]
fn 되돌릴_때_lore가_둔_꼴이_아닌_파일은_지우지_않는다() {
    let dir = repo("payment");
    let origins = enable_origins(dir.path());
    let mut attached = attach_input("github");
    attached["origin_file"] = json!(LINK);
    attach(dir.path(), &attached, "board.md", BOARD.as_bytes());
    // 손으로 origin을 다른 파일로 바꾼 노트다.
    let text = read(dir.path(), PATH).replace(&format!("origin: {ORIGIN}"), "origin: README.md");
    std::fs::write(dir.path().join(PATH), text).unwrap();

    let report = add(dir.path(), &input("github", "v2"), "2026-11-20");
    assert_eq!(report["change"], "updated");
    assert!(report.get("removed").is_none());
    assert!(dir.path().join("README.md").exists());
    assert!(origins.path().join(ORIGIN_NAME).exists());
}

/// 0.8.0, 0.9.0처럼 원문을 레포에 둔 노트와 그 원문을 커밋해 둔다.
fn repo_original(dir: &Path) -> &'static str {
    let repo_origin = "docs/origins/SRC-20261110-retry-count.md";
    std::fs::create_dir_all(dir.join("docs/origins")).unwrap();
    std::fs::write(dir.join(repo_origin), BOARD).unwrap();
    let hash = lore::source::sha256_hex(BOARD.as_bytes());
    std::fs::write(
        dir.join(PATH),
        format!(
            "---
id: SRC-20261110-retry-count
title: 재시도 횟수 상향 요청
kind: discussion # discussion | client-doc | evidence | reference
channel: github
origin: {repo_origin}
origin_version: {hash}
origin_file: {LINK}
extracted_at: 2026-11-11
sensitivity: normal # normal | sensitive
---

- 5회까지 늘려 달라고 요청
"
        ),
    )
    .unwrap();
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", "repo original"]);
    repo_origin
}

#[test]
fn 레포에_실린_원문을_다시_붙이면_원문_폴더로_옮기고_레포의_파일을_지운다() {
    let dir = repo("payment");
    let origins = enable_origins(dir.path());
    let repo_origin = repo_original(dir.path());

    let mut again = attach_input("github");
    again["origin_file"] = json!(LINK);
    let file = dir.path().join(repo_origin).display().to_string();
    let output = lore_with_input(
        dir.path(),
        &["add", "source", "--attach", &file, "--date", "2026-11-20"],
        &again.to_string(),
    );
    let report = json(&output);
    assert_eq!(report["change"], "updated", "{report}");
    assert_eq!(report["id"], "SRC-20261110-retry-count");
    assert_eq!(report["removed"], repo_origin);
    assert_eq!(report["attached"], shown(origins.path(), ORIGIN_NAME));
    assert!(!dir.path().join(repo_origin).exists());
    assert_eq!(
        std::fs::read_to_string(origins.path().join(ORIGIN_NAME)).unwrap(),
        BOARD
    );
    let text = read(dir.path(), PATH);
    assert!(text.contains(&format!("origin: {ORIGIN}\n")), "{text}");
    assert!(text.contains(&format!("origin_file: {LINK}\n")), "{text}");
}

#[test]
fn 레포에_실린_원문을_외부_링크로_되돌리면_레포의_파일을_지운다() {
    let dir = repo("payment");
    let _origins = enable_origins(dir.path());
    let repo_origin = repo_original(dir.path());
    let report = add(dir.path(), &input("kakaotalk", "v2"), "2026-11-20");
    assert_eq!(report["change"], "updated", "{report}");
    assert_eq!(report["removed"], repo_origin);
    assert!(!dir.path().join(repo_origin).exists());
}

#[test]
fn 채널을_머리말에_적고_채널이_없던_노트는_판이_같아도_채널을_채운다() {
    let dir = repo("payment");
    let old = "docs/sources/SRC-20261020-incident-thread.md";
    assert!(!read(dir.path(), old).contains("channel:"));
    let same = json!({
        "title": "중복 결제 대응 스레드", "slug": "incident-thread", "kind": "discussion",
        "channel": "github", "origin": "https://example.slack.com/archives/C1/p1",
        "origin_version": "2026-10-20T18:00:00+09:00", "occurred_at": "2026-10-20",
        "body": "## 요약\n"
    })
    .to_string();
    let report = add(dir.path(), &same, "2026-11-20");
    assert_eq!(report["change"], "updated");
    assert!(read(dir.path(), old).contains("\nchannel: github\n"));
    assert_eq!(add(dir.path(), &same, "2026-11-21")["change"], "unchanged");
}

#[test]
fn 원래_파일_없이_붙인_노트는_같은_아이디의_링크_입력으로_되돌리고_원문을_지운다() {
    let dir = repo("payment");
    let origins = enable_origins(dir.path());
    let kept = origins.path().join(ORIGIN_NAME);
    // md를 그대로 붙여 origin_file이 없는 노트다.
    let mut attached = attach_input("github");
    attached.as_object_mut().unwrap().remove("origin_file");
    attached
        .as_object_mut()
        .unwrap()
        .remove("origin_file_version");
    attach(dir.path(), &attached, "board.md", BOARD.as_bytes());
    assert!(!read(dir.path(), PATH).contains("origin_file"));
    let fallback = "https://drive.google.com/file/d/board-text";
    let back = |slug: &str, origin: &str| {
        json!({
            "title": "재시도 횟수 상향 요청", "slug": slug, "kind": "discussion",
            "channel": "kakaotalk", "origin": origin, "origin_version": "v1",
            "occurred_at": "2026-11-10"
        })
        .to_string()
    };

    // local: 원본을 그대로 origin으로 넣으면 등급만 바뀌고 원문은 남는다.
    let report = add(dir.path(), &back("retry-count", ORIGIN), "2026-11-20");
    assert_eq!(report["change"], "updated");
    assert!(report.get("removed").is_none());
    assert!(kept.exists());

    // 슬러그가 다르면 같은 노트로 보지 않는다.
    let other = add(dir.path(), &back("other-slug", fallback), "2026-11-20");
    assert_eq!(other["change"], "created");
    assert_eq!(other["id"], "SRC-20261110-other-slug");
    assert!(kept.exists());
    std::fs::remove_file(dir.path().join(other["path"].as_str().unwrap())).unwrap();

    // 원래 슬러그와 발생일로 외부 링크를 넣으면 같은 노트를 링크 노트로 되돌린다.
    let report = add(dir.path(), &back("retry-count", fallback), "2026-11-20");
    assert_eq!(report["change"], "updated", "{report}");
    assert_eq!(report["id"], "SRC-20261110-retry-count");
    assert_eq!(report["sensitivity"], "sensitive");
    assert_eq!(report["removed"], kept.display().to_string());
    assert!(!kept.exists());
    let text = read(dir.path(), PATH);
    assert!(text.contains(&format!("origin: {fallback}\n")), "{text}");
    assert!(!text.contains("5회까지"), "{text}");
    assert!(lore_in(dir.path(), &["build"]).status.success());
    let check = json(&lore_in(dir.path(), &["check"]));
    let grade = check["checks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == "sensitivity")
        .unwrap();
    assert_eq!(grade["status"], "pass", "{grade}");
}

#[test]
fn 같은_아이디의_노트가_링크_노트면_되돌리지_않고_아이디_겹침이다() {
    let dir = repo("payment");
    add(dir.path(), &input("github", "v1"), "2026-11-11");
    let mut other: Value = serde_json::from_str(&input("github", "v1")).unwrap();
    other["origin"] = json!("https://example.com/threads/other");
    let output = lore_with_input(dir.path(), &["add", "source"], &other.to_string());
    assert_eq!(json(&output)["error"]["code"], "id_exists");
}
