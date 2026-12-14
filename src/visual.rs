//! `--html`: `lore impact`와 `lore why`의 결과를 브라우저로 여는 HTML 한 장으로 쓴다.
//!
//! HTML 틀(`visual.html`)은 바이너리에 들어 있고, 여기서는 명령의 결과와 화면에 나오는 노드의
//! 문서(본문, 근거 소스 노트)를 모아 틀에 끼워 넣기만 한다. 배치는 브라우저가 데이터에서 계산한다.
//! 생성 시각이나 난수를 넣지 않으므로 같은 입력에는 같은 바이트를 낸다.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use rusqlite::{Connection, OptionalExtension};
use serde::Serialize;

use crate::build;
use crate::config::Config;
use crate::db::{self, database_error};
use crate::error::LoreError;
use crate::graph::EdgeKind;
use crate::impact::ImpactReport;
use crate::output::{self, Outcome};
use crate::source::id_date;
use crate::why::{Record, WhyReport};

/// HTML 틀. 자리 표시를 데이터 JSON으로 바꾼다.
const TEMPLATE: &str = include_str!("visual.html");
const PLACEHOLDER: &str = "/*LORE_DATA*/null";

/// 틀에 넣는 데이터.
#[derive(Serialize)]
struct Page<'a, T> {
    /// `impact` 또는 `why`. 어느 화면을 그릴지 정한다.
    view: &'static str,
    version: &'static str,
    report: &'a T,
    /// 엣지 종류의 사람용 이름. 사람용 텍스트 출력과 같은 말을 쓰기 위해 넘긴다.
    edge_labels: BTreeMap<&'static str, &'static str>,
    /// 화면에 나오는 노드의 문서. 상세 패널이 쓴다.
    docs: BTreeMap<String, Doc>,
}

/// 노드 하나의 문서. `--depth`와 상관없이 본문을 담는다.
#[derive(Debug, Serialize)]
struct Doc {
    kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    title: Option<String>,
    path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    date: Option<String>,
    /// 결정의 머리말 `status`.
    #[serde(skip_serializing_if = "Option::is_none")]
    status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    body: Option<String>,
    /// 이 기록의 근거가 된 소스 노트.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    sources: Vec<String>,
}

/// 결과 JSON에 HTML 경로를 붙인다.
#[derive(Serialize)]
struct WithHtml<'a, T> {
    #[serde(flatten)]
    report: &'a T,
    #[serde(skip_serializing_if = "Option::is_none")]
    html: Option<&'a str>,
}

/// 명령이 성공했을 때. `--html`을 줬으면 JSON에는 `html`을, 사람용 텍스트에는 마지막 줄을 붙인다.
pub fn success<T: Serialize>(
    report: &T,
    html: Option<&str>,
    for_human: bool,
    text: impl FnOnce(&T) -> String,
) -> Outcome {
    output::success(&WithHtml { report, html }, for_human, |with| {
        let mut out = text(with.report);
        if let Some(path) = with.html {
            out.push_str(&format!("\n\nHTML  {path}"));
        }
        out
    })
}

/// `lore impact`의 결과를 그래프 화면으로 쓴다.
pub fn write_impact(
    config: &Config,
    cwd: &Path,
    report: &ImpactReport,
    path: &str,
) -> Result<(), LoreError> {
    let mut ids = BTreeSet::new();
    ids.insert(report.target.id.clone());
    for items in [
        &report.features,
        &report.files,
        &report.tests,
        &report.decisions,
        &report.incidents,
    ] {
        for item in items {
            ids.insert(item.id.clone());
            for step in &item.path {
                ids.insert(step.src.clone());
                ids.insert(step.dst.clone());
            }
        }
    }
    write(config, cwd, "impact", report, ids, path)
}

/// `lore why`의 결과를 타임라인 화면으로 쓴다.
pub fn write_why(
    config: &Config,
    cwd: &Path,
    report: &WhyReport,
    path: &str,
) -> Result<(), LoreError> {
    fn record_ids(record: &Record, ids: &mut BTreeSet<String>) {
        ids.insert(record.id.clone());
        ids.extend(record.features.iter().cloned());
        ids.extend(record.related.iter().cloned());
        ids.extend(record.supersedes.iter().cloned());
        ids.extend(record.superseded_by.iter().cloned());
        for source in record.sources.iter().flatten() {
            record_ids(source, ids);
        }
    }

    let mut ids = BTreeSet::new();
    ids.insert(report.target.id.clone());
    for feature in &report.features {
        ids.insert(feature.id.clone());
        for record in feature.decisions.iter().chain(&feature.incidents) {
            record_ids(record, &mut ids);
        }
    }
    for record in &report.records {
        record_ids(record, &mut ids);
    }
    write(config, cwd, "why", report, ids, path)
}

fn write<T: Serialize>(
    config: &Config,
    cwd: &Path,
    view: &'static str,
    report: &T,
    ids: BTreeSet<String>,
    path: &str,
) -> Result<(), LoreError> {
    // 조회가 방금 디비를 최신으로 맞췄으므로 그대로 연다.
    let conn = db::open(&build::db_path(config))?;
    let page = Page {
        view,
        version: db::LORE_VERSION,
        report,
        edge_labels: EdgeKind::ALL
            .into_iter()
            .map(|kind| (kind.name(), kind.label()))
            .collect(),
        docs: docs(&conn, ids)?,
    };
    let html = render(&page);
    std::fs::write(cwd.join(path), html).map_err(|error| LoreError::Io {
        path: path.to_string(),
        message: error.to_string(),
    })
}

/// 틀에 데이터를 끼운다.
fn render<T: Serialize>(page: &Page<'_, T>) -> String {
    let json = serde_json::to_string(page).expect("출력 구조체는 항상 JSON으로 바꿀 수 있다");
    TEMPLATE.replacen(PLACEHOLDER, &escape_script(&json), 1)
}

/// `<script>` 안에 넣을 JSON. 본문에 `</script>`나 `<!--`가 있어도 태그가 끝나지 않게 한다.
///
/// JSON의 구조 문자에는 `<`, `>`, `&`가 없으므로 문자열 안의 글자만 바뀌고, `JSON.parse`가 원래대로 읽는다.
fn escape_script(json: &str) -> String {
    let mut out = String::with_capacity(json.len());
    for c in json.chars() {
        match c {
            '<' => out.push_str("\\u003c"),
            '>' => out.push_str("\\u003e"),
            '&' => out.push_str("\\u0026"),
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            _ => out.push(c),
        }
    }
    out
}

/// `ids`의 문서와, 그 문서의 근거가 된 소스 노트의 문서를 읽는다. 디비에 없는 ID는 건너뛴다.
fn docs(conn: &Connection, ids: BTreeSet<String>) -> Result<BTreeMap<String, Doc>, LoreError> {
    let mut docs = BTreeMap::new();
    let mut queue: Vec<String> = ids.into_iter().collect();
    while let Some(id) = queue.pop() {
        if docs.contains_key(&id) {
            continue;
        }
        let Some(doc) = doc(conn, &id)? else {
            continue;
        };
        queue.extend(doc.sources.iter().cloned());
        docs.insert(id, doc);
    }
    Ok(docs)
}

fn doc(conn: &Connection, id: &str) -> Result<Option<Doc>, LoreError> {
    let node: Option<(String, Option<String>, String, Option<String>)> = conn
        .query_row(
            "SELECT kind, title, source_path, frontmatter FROM nodes WHERE id = ?1",
            [id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .optional()
        .map_err(database_error)?;
    let Some((kind, title, path, frontmatter)) = node else {
        return Ok(None);
    };
    let status = (kind == "decision")
        .then(|| {
            frontmatter
                .as_deref()
                .and_then(|text| serde_json::from_str::<serde_json::Value>(text).ok())
                .and_then(|value| value.get("status")?.as_str().map(str::to_string))
        })
        .flatten();
    let body: Option<String> = conn
        .query_row("SELECT body FROM content WHERE id = ?1", [id], |row| {
            row.get(0)
        })
        .optional()
        .map_err(database_error)?;
    let sources = if matches!(kind.as_str(), "decision" | "incident") {
        let mut stmt = conn
            .prepare_cached(
                "SELECT src FROM edges WHERE dst = ?1 AND kind = 'supports' ORDER BY src",
            )
            .map_err(database_error)?;
        let rows = stmt
            .query_map([id], |row| row.get::<_, String>(0))
            .map_err(database_error)?;
        rows.collect::<Result<_, _>>().map_err(database_error)?
    } else {
        Vec::new()
    };
    Ok(Some(Doc {
        date: id_date(id),
        kind,
        title: title.filter(|title| !title.is_empty()),
        path,
        status,
        body: body.filter(|body| !body.trim().is_empty()),
        sources,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 스크립트_안의_json은_태그를_끝내지_않는다() {
        let json = serde_json::to_string(&"</script><!-- a & b").unwrap();
        let escaped = escape_script(&json);
        assert!(!escaped.contains('<'));
        assert_eq!(
            serde_json::from_str::<String>(&escaped).unwrap(),
            "</script><!-- a & b"
        );
    }

    #[test]
    fn 틀에는_데이터_자리가_하나_있다() {
        assert_eq!(TEMPLATE.matches(PLACEHOLDER).count(), 1);
    }
}
