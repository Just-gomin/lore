//! `lore add source`: 입력 JSON 한 건을 받아 민감도 등급을 적용하고 소스 노트를 만들거나 갱신한다.
//!
//! 정제는 lore 밖에서 끝난다. 여기서는 형식을 검사하고 등급 규칙대로 남길 것을 고른다.
//! `--attach`로 받은 텍스트 원문은 레포 밖 원문 폴더(`origins.dir`)에 복사하고, 소스 노트의 `origin`은
//! 기기마다 다른 경로 대신 `local:<소스 노트 ID>.<확장자>`로 그 파일을 가리킨다. 레포에는 원문을 두지 않는다.

use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::{Map, Value};

use crate::add::{scalar, today};
use crate::config::{Config, LOCAL_PREFIX, Sensitivity, is_repo_path, local_origin};
use crate::error::{LoreError, Problem};
use crate::source::{self, Kind, Record, SourceNote, is_iso_date, is_slug};

const FIELDS: [&str; 10] = [
    "title",
    "slug",
    "kind",
    "channel",
    "origin",
    "origin_version",
    "origin_file",
    "origin_file_version",
    "occurred_at",
    "body",
];
/// 원문 폴더에 둘 수 있는 원문의 확장자. 텍스트만 받는다.
const ATTACH_EXTENSIONS: [&str; 2] = ["md", "txt"];

/// `--attach`로 받은 텍스트 파일.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attachment {
    /// 명령에 적은 그대로의 경로. 문제에 적는다.
    pub name: String,
    /// 읽을 파일의 경로.
    pub file: PathBuf,
}
const KINDS: [&str; 4] = ["discussion", "client-doc", "evidence", "reference"];

/// 형식 검사를 마친 입력.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceInput {
    pub title: String,
    pub slug: String,
    pub kind: String,
    pub channel: String,
    /// `--attach`를 쓰면 비어 있다. lore가 `local:<소스 노트 ID>.<확장자>`와 원문의 sha256으로 채운다.
    pub origin: String,
    pub origin_version: String,
    /// 외부에 둔 원래 파일의 링크와 sha256. `--attach`와 함께만 받는다.
    pub origin_file: Option<String>,
    pub origin_file_version: Option<String>,
    pub occurred_at: String,
    /// 민감 채널은 내용을 읽지 않고 넘길 수 있으므로 빠져도 된다.
    pub body: String,
}

/// 소스 노트 파일에 일어난 일.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Change {
    Created,
    Updated,
    Unchanged,
}

impl Change {
    fn label(self) -> &'static str {
        match self {
            Change::Created => "만듦",
            Change::Updated => "바꿈",
            Change::Unchanged => "그대로",
        }
    }
}

/// 추가 결과. JSON 출력이 된다.
#[derive(Debug, Serialize)]
pub struct AddSourceReport {
    pub id: String,
    pub path: String,
    pub sensitivity: Sensitivity,
    pub change: Change,
    /// 원문 폴더에 둔 원문의 이 기기 경로. `--attach`를 썼을 때만 있다.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attached: Option<String>,
    /// 지운 옛 원문. 원문을 두던 노트를 외부 링크로 되돌렸거나, 레포에 실린 원문을 원문 폴더로 옮겼을 때만 있다.
    /// 레포 안 파일이면 프로젝트 홈 기준 경로, 원문 폴더의 파일이면 이 기기의 경로다.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub removed: Option<String>,
}

/// 입력 JSON을 읽어 항목을 검사한다. `name`은 문제에 적을 입력의 이름이다.
///
/// `attached`면 `origin`과 `origin_version`은 lore가 정하므로 받지 않고, 아니면 `origin_file`과
/// `origin_file_version`을 받지 않는다.
pub fn parse_input(name: &str, text: &str, attached: bool) -> Result<SourceInput, LoreError> {
    let invalid = |problems| LoreError::InvalidInput { problems };
    let problem =
        |field: Option<&str>, code, message: String| Problem::new(name, field, code, message);
    let value: Value = serde_json::from_str(text)
        .map_err(|error| invalid(vec![problem(None, "invalid_json", error.to_string())]))?;
    let Some(map) = value.as_object() else {
        return Err(invalid(vec![problem(
            None,
            "invalid_json",
            "입력은 JSON 객체 하나여야 합니다.".to_string(),
        )]));
    };

    let mut problems = Vec::new();
    for key in map.keys() {
        if !FIELDS.contains(&key.as_str()) {
            problems.push(problem(
                Some(key),
                "unknown_field",
                format!("{key}는 받지 않는 항목입니다."),
            ));
        }
    }
    let given = |key: &str| !matches!(map.get(key), None | Some(Value::Null));
    let misplaced: &[(&str, &str)] = if attached {
        &[
            (
                "origin",
                "--attach를 쓰면 origin은 lore가 local:<소스 노트 ID>.<확장자>로 정합니다. 외부에 둔 원래 파일의 링크는 origin_file에 넣으세요.",
            ),
            (
                "origin_version",
                "--attach를 쓰면 origin_version은 lore가 원문의 sha256으로 정합니다. 원래 파일의 sha256은 origin_file_version에 넣으세요.",
            ),
        ]
    } else {
        &[
            (
                "origin_file",
                "origin_file은 --attach로 원문을 원문 폴더에 둘 때만 받습니다.",
            ),
            (
                "origin_file_version",
                "origin_file_version은 --attach로 원문을 원문 폴더에 둘 때만 받습니다.",
            ),
        ]
    };
    for (key, message) in misplaced {
        if given(key) {
            problems.push(problem(Some(key), "unexpected_field", message.to_string()));
        }
    }
    let mut field = |key: &'static str, required: bool| -> String {
        match map.get(key) {
            None | Some(Value::Null) if required => {
                problems.push(problem(
                    Some(key),
                    "missing_field",
                    format!("필수 항목 {key}가 없습니다."),
                ));
                String::new()
            }
            None | Some(Value::Null) => String::new(),
            Some(Value::String(text)) => text.clone(),
            Some(_) => {
                problems.push(problem(
                    Some(key),
                    "invalid_type",
                    format!("{key}는 문자열이어야 합니다."),
                ));
                String::new()
            }
        }
    };
    let input = SourceInput {
        title: field("title", true).trim().to_string(),
        slug: field("slug", true),
        kind: field("kind", true),
        channel: field("channel", true),
        origin: field("origin", !attached),
        origin_version: field("origin_version", !attached),
        origin_file: Some(field("origin_file", false)).filter(|text| !text.is_empty()),
        origin_file_version: Some(field("origin_file_version", false))
            .filter(|text| !text.is_empty()),
        occurred_at: field("occurred_at", true),
        body: field("body", false),
    };
    check_values(name, map, &input, &mut problems);

    if problems.is_empty() {
        Ok(input)
    } else {
        problems.sort();
        Err(invalid(problems))
    }
}

/// 값이 있는 항목의 형식을 본다. 빠진 항목은 이미 보고했다.
fn check_values(
    name: &str,
    map: &Map<String, Value>,
    input: &SourceInput,
    problems: &mut Vec<Problem>,
) {
    let present = |key: &str| map.get(key).is_some_and(Value::is_string);
    let mut bad = |key: &str, message: String| {
        problems.push(Problem::new(name, Some(key), "invalid_value", message));
    };
    if present("slug") && !is_slug(&input.slug) {
        bad(
            "slug",
            "slug는 영문 소문자, 숫자, -로 된 슬러그여야 합니다.".to_string(),
        );
    }
    if present("kind") && !KINDS.contains(&input.kind.as_str()) {
        bad(
            "kind",
            format!("kind는 {} 중 하나여야 합니다.", KINDS.join(", ")),
        );
    }
    if present("occurred_at") && !is_iso_date(&input.occurred_at) {
        bad(
            "occurred_at",
            "occurred_at은 YYYY-MM-DD여야 합니다.".to_string(),
        );
    }
    for key in [
        "title",
        "channel",
        "origin",
        "origin_version",
        "origin_file",
        "origin_file_version",
    ] {
        if present(key) && map[key].as_str().is_some_and(|text| text.trim().is_empty()) {
            bad(key, format!("{key}가 비어 있습니다."));
        }
    }
}

/// 등급을 적용해 소스 노트를 만들거나 갱신한다. `date`는 `extracted_at`이며 없으면 오늘이다.
///
/// `attachment`가 있으면 그 텍스트를 `<origins.dir>/<소스 노트 ID>.<확장자>`로 복사하고, `origin`에
/// `local:<소스 노트 ID>.<확장자>`를 적는다. 링크를 `origin`으로 두던 노트는 입력의 `origin_file`로 찾아
/// 그 노트를 갱신한다. 같은 ID의 노트가 레포에 원문을 두던 노트면 원문을 원문 폴더로 옮기고 레포의 파일을 지운다.
///
/// `attachment` 없이 넘긴 링크가 어떤 노트의 `origin_file`이면 그 노트를 링크 노트로 되돌리고,
/// 그 노트가 두던 원문을 지운다. 원문을 지우는 곳은 여기뿐이다.
pub fn add_source(
    config: &Config,
    input: &SourceInput,
    attachment: Option<&Attachment>,
    date: Option<&str>,
) -> Result<AddSourceReport, LoreError> {
    let sensitivity = config.sensitivity(&input.channel);
    if sensitivity == Sensitivity::Excluded {
        return Err(LoreError::ExcludedChannel {
            channel: input.channel.clone(),
        });
    }

    let new_id = format!("SRC-{}-{}", input.occurred_at.replace('-', ""), input.slug);
    let text = attachment
        .map(|attachment| read_attachment(config, input, attachment))
        .transpose()?;

    // 레포의 다른 문서에 있는 문제는 소스 노트 추가를 막지 않는다.
    let (corpus, _) = source::read_lenient(config);
    let find = |matches: &dyn Fn(&SourceNote) -> bool| {
        corpus
            .of_kind(Kind::Source)
            .find_map(|doc| match &doc.record {
                Record::Source(note) if matches(note) => Some((doc, note)),
                _ => None,
            })
    };
    // 같은 ID의 노트가 lore가 둔 꼴의 원문(레포 안 파일이나 원문 폴더의 파일)을 가리키면 그 노트다.
    let same_id_with_original = || {
        let doc = corpus.get(&new_id)?;
        match &doc.record {
            Record::Source(note) if is_kept_original(&note.origin, &new_id) => Some((doc, note)),
            _ => None,
        }
    };
    let existing = match &text {
        Some(text) => {
            let origin = text.origin(&new_id);
            find(&|note| note.origin == origin)
                .or_else(|| {
                    // 링크를 origin으로 두던 노트에 원문을 붙이는 경우다.
                    let link = input.origin_file.as_deref()?;
                    find(&|note| note.origin == link)
                })
                // 레포에 실린 원문을 원문 폴더로 옮기거나, 확장자를 바꿔 다시 붙이는 경우다.
                .or_else(same_id_with_original)
        }
        None => find(&|note| note.origin == input.origin)
            .or_else(|| {
                // 원문을 두던 노트를 외부 링크로 되돌리는 경우다.
                find(&|note| note.origin_file.as_deref() == Some(input.origin.as_str()))
            })
            .or_else(|| {
                // 원래 파일 없이 md, txt를 그대로 붙인 노트는 origin_file이 없다.
                // 같은 ID의 노트가 lore가 둔 원문을 가리키면 그 노트를 링크로 되돌린다.
                if is_repo_path(&input.origin) || local_origin(&input.origin).is_some() {
                    return None;
                }
                same_id_with_original()
            }),
    };

    let (id, path) = match existing {
        Some((doc, _)) => (doc.id.clone(), doc.path.clone()),
        None => {
            let id = new_id;
            let path = format!("{}/{}/{id}.md", config.docs, Kind::Source.folder());
            if corpus.get(&id).is_some() || config.root.join(&path).exists() {
                let hint = text.as_ref().and_then(|_| match &corpus.get(&id)?.record {
                    Record::Source(note)
                        if !is_repo_path(&note.origin) && local_origin(&note.origin).is_none() =>
                    {
                        Some(format!(
                            "이 노트의 원문을 원문 폴더에 두려는 것이면 입력의 origin_file에 그 노트의 origin('{}')을 넣으세요.",
                            note.origin
                        ))
                    }
                    _ => None,
                });
                return Err(LoreError::IdExists { id, path, hint });
            }
            (id, path)
        }
    };
    let original = text.map(|text| Original {
        origin: text.origin(&id),
        file: text.dir.join(text.name(&id)),
        hash: source::sha256_hex(&text.bytes),
        bytes: text.bytes,
    });
    let (origin, origin_version) = match &original {
        Some(original) => (original.origin.as_str(), original.hash.as_str()),
        None => (input.origin.as_str(), input.origin_version.as_str()),
    };
    let attached = original
        .as_ref()
        .map(|original| original.file.display().to_string());
    // 노트가 두던 옛 원문. lore가 둔 꼴(<노트 ID>.md, .txt)이고 이 기기에 있는 파일만 지운다.
    let removed = existing
        .filter(|(_, note)| note.origin != origin)
        .and_then(|(_, note)| kept_file(config, &note.origin, &id));

    // 원문 폴더의 원문이 지워졌거나 손으로 바뀌었으면 노트가 같아도 원문을 다시 둔다.
    let original_kept = original.as_ref().is_none_or(|original| {
        std::fs::read(&original.file).is_ok_and(|bytes| bytes == original.bytes)
    });
    if let Some((_, note)) = existing
        && note.origin == origin
        && note.origin_version == origin_version
        && note.sensitivity == sensitivity.name()
        && note.channel.as_deref() == Some(input.channel.as_str())
        && original_kept
        && (original.is_none()
            || (note.origin_file == input.origin_file
                && note.origin_file_version == input.origin_file_version))
    {
        return Ok(AddSourceReport {
            id,
            path,
            sensitivity,
            change: Change::Unchanged,
            attached,
            removed: None,
        });
    }

    let extracted_at = date.map_or_else(today, str::to_string);
    let text = render(
        &id,
        input,
        origin,
        origin_version,
        &extracted_at,
        sensitivity,
    );
    let mut problems = Vec::new();
    source::parse_document(
        &path,
        &text,
        source::sha256_hex(text.as_bytes()),
        Kind::Source,
        &mut problems,
    );
    if !problems.is_empty() {
        problems.sort();
        return Err(LoreError::InvalidSources { problems });
    }

    let io_error = |file: &Path, error: std::io::Error| LoreError::Io {
        path: file
            .strip_prefix(&config.root)
            .unwrap_or(file)
            .display()
            .to_string(),
        message: error.to_string(),
    };
    let write = |file: &Path, bytes: &[u8]| -> Result<(), LoreError> {
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir).map_err(|error| io_error(file, error))?;
        }
        std::fs::write(file, bytes).map_err(|error| io_error(file, error))
    };
    if let Some(original) = &original
        && !original_kept
    {
        write(&original.file, &original.bytes)?;
    }
    write(&config.root.join(&path), text.as_bytes())?;
    if let Some((_, file)) = &removed {
        std::fs::remove_file(file).map_err(|error| io_error(file, error))?;
    }

    Ok(AddSourceReport {
        id,
        path,
        sensitivity,
        change: if existing.is_some() {
            Change::Updated
        } else {
            Change::Created
        },
        attached,
        removed: removed.map(|(shown, _)| shown),
    })
}

/// `origin`이 lore가 소스 노트 `id`의 원문을 둔 꼴인지. 원문 폴더의 `local:<id>.md`(`.txt`)이거나,
/// 0.8.0, 0.9.0이 레포에 두던 `<폴더>/<id>.md`(`.txt`)다.
fn is_kept_original(origin: &str, id: &str) -> bool {
    let name = match local_origin(origin) {
        Some(Ok(name)) => name,
        Some(Err(())) => return false,
        None if is_repo_path(origin) => origin.rsplit('/').next().unwrap_or_default(),
        None => return false,
    };
    ATTACH_EXTENSIONS
        .iter()
        .any(|extension| name == format!("{id}.{extension}"))
}

/// lore가 둔 꼴의 옛 원문이 이 기기에 있으면, 알릴 이름과 그 파일.
fn kept_file(config: &Config, origin: &str, id: &str) -> Option<(String, PathBuf)> {
    if !is_kept_original(origin, id) {
        return None;
    }
    let found = match local_origin(origin) {
        Some(name) => {
            let file = config.local_file(name.ok()?)?;
            (file.display().to_string(), file)
        }
        None => (origin.to_string(), config.root.join(origin)),
    };
    found.1.is_file().then_some(found)
}

/// 검사를 마친 `--attach` 파일. 둘 경로는 소스 노트의 ID가 정해진 뒤에 정한다.
struct AttachedText {
    /// 이 기기의 원문 폴더.
    dir: PathBuf,
    extension: String,
    bytes: Vec<u8>,
}

impl AttachedText {
    /// 소스 노트 `id`의 원문 파일 이름.
    fn name(&self, id: &str) -> String {
        format!("{id}.{}", self.extension)
    }

    /// 소스 노트 `id`의 `origin`. 기기마다 다른 경로 대신 파일 이름만 적는다.
    fn origin(&self, id: &str) -> String {
        format!("{LOCAL_PREFIX}{}", self.name(id))
    }
}

/// 원문 폴더에 둘 원문.
struct Original {
    /// 소스 노트의 `origin`. `local:<id>.<확장자>`다.
    origin: String,
    /// 이 기기에서 쓸 파일.
    file: PathBuf,
    bytes: Vec<u8>,
    hash: String,
}

/// `--attach` 파일을 원문 폴더에 둘 수 있는지 보고 읽는다.
///
/// 일반 등급이면서 `originals: local`을 켠 채널의 md, txt 텍스트만, 상한 크기까지 받는다.
fn read_attachment(
    config: &Config,
    input: &SourceInput,
    attachment: &Attachment,
) -> Result<AttachedText, LoreError> {
    let name = attachment.name.as_str();
    let reject = |code: &'static str, message: String| LoreError::InvalidInput {
        problems: vec![Problem::new(name, None, code, message)],
    };
    let Some(dir) = &config.origins.local else {
        return Err(reject(
            "origins_dir_missing",
            "lore.config.yaml에 origins.dir이 없어 원문을 둘 곳이 없습니다. 레포 밖 폴더(예: ~/lore-origins/<프로젝트>)를 적거나, --attach 없이 원본 링크를 origin으로 넘기세요.".to_string(),
        ));
    };
    if !config.keeps_originals(&input.channel) {
        return Err(reject(
            "attach_not_allowed",
            format!(
                "채널 '{}'의 원문은 두지 않습니다. normal 등급이면서 originals: local을 켠 채널만 --attach를 받습니다.",
                input.channel
            ),
        ));
    }
    let extension = attachment
        .file
        .extension()
        .map(|extension| extension.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    if !ATTACH_EXTENSIONS.contains(&extension.as_str()) {
        return Err(reject(
            "attach_unsupported",
            format!(
                "원문 폴더에는 텍스트({})만 둡니다. 다른 형식은 추출기로 텍스트를 만들어 넘기고, 원래 파일은 외부 폴더에 두세요.",
                ATTACH_EXTENSIONS.join(", ")
            ),
        ));
    }
    let io_error = |error: std::io::Error| LoreError::Io {
        path: name.to_string(),
        message: error.to_string(),
    };
    let too_large = |size: u64| {
        reject(
            "attach_too_large",
            format!(
                "원문이 {size}바이트라 상한 {}바이트(origins.max_bytes)를 넘습니다.",
                config.origins.max_bytes
            ),
        )
    };
    let size = std::fs::metadata(&attachment.file).map_err(io_error)?.len();
    if size > config.origins.max_bytes {
        return Err(too_large(size));
    }
    let bytes = std::fs::read(&attachment.file).map_err(io_error)?;
    if bytes.len() as u64 > config.origins.max_bytes {
        return Err(too_large(bytes.len() as u64));
    }
    if std::str::from_utf8(&bytes).is_err() {
        return Err(reject(
            "attach_not_text",
            "UTF-8 텍스트가 아닙니다. 다른 인코딩이면 UTF-8로 바꿔 넘기세요(예: iconv -f cp949 -t utf-8)."
                .to_string(),
        ));
    }
    Ok(AttachedText {
        dir: dir.clone(),
        extension,
        bytes,
    })
}

/// 머리말은 기획서 2장의 소스 노트 템플릿과 같다. 민감 등급은 본문을 남기지 않는다.
fn render(
    id: &str,
    input: &SourceInput,
    origin: &str,
    origin_version: &str,
    extracted_at: &str,
    sensitivity: Sensitivity,
) -> String {
    let mut text = format!(
        "---\n\
         id: {id}\n\
         title: {}\n\
         kind: {} # discussion | client-doc | evidence | reference\n\
         channel: {}\n\
         origin: {}\n\
         origin_version: {}\n",
        scalar(&input.title),
        input.kind,
        scalar(&input.channel),
        scalar(origin),
        scalar(origin_version),
    );
    if let Some(link) = &input.origin_file {
        text.push_str(&format!("origin_file: {}\n", scalar(link)));
    }
    if let Some(version) = &input.origin_file_version {
        text.push_str(&format!("origin_file_version: {}\n", scalar(version)));
    }
    text.push_str(&format!(
        "extracted_at: {extracted_at}\n\
         sensitivity: {} # normal | sensitive\n\
         ---\n",
        sensitivity.name(),
    ));
    let body = input.body.trim();
    if sensitivity == Sensitivity::Normal && !body.is_empty() {
        text.push('\n');
        text.push_str(body);
        text.push('\n');
    }
    text
}

/// 사람용 추가 결과.
pub fn render_report(report: &AddSourceReport) -> String {
    let mut text = format!(
        "lore add source: {} ({})\n  문서  {}\n  등급  {}",
        report.id,
        report.change.label(),
        report.path,
        report.sensitivity.name()
    );
    if let Some(attached) = &report.attached {
        text.push_str(&format!("\n  원문  {attached}"));
    }
    if let Some(removed) = &report.removed {
        text.push_str(&format!("\n  지움  {removed}"));
    }
    if report.change != Change::Unchanged {
        text.push_str("\n\nlore build로 인덱스를 다시 만드세요.");
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn codes(result: Result<SourceInput, LoreError>) -> Vec<(String, &'static str)> {
        let Err(LoreError::InvalidInput { problems }) = result else {
            panic!("InvalidInput이 아니다");
        };
        problems
            .iter()
            .map(|p| (p.field.clone().unwrap_or_default(), p.code))
            .collect()
    }

    #[test]
    fn 원문을_붙이면_origin은_받지_않고_원래_파일_항목을_받는다() {
        let base = r#""title": "회의", "slug": "board", "kind": "discussion", "channel": "meeting", "occurred_at": "2026-11-10""#;
        let input = parse_input(
            "-",
            &format!(r#"{{{base}, "origin_file": "https://drive.google.com/file/d/board", "origin_file_version": "abc"}}"#),
            true,
        )
        .unwrap();
        assert_eq!(input.origin, "");
        assert_eq!(
            input.origin_file.as_deref(),
            Some("https://drive.google.com/file/d/board")
        );
        assert_eq!(input.origin_file_version.as_deref(), Some("abc"));
        assert_eq!(
            parse_input("-", &format!("{{{base}}}"), true)
                .unwrap()
                .origin_file,
            None
        );

        assert_eq!(
            codes(parse_input(
                "-",
                &format!(r#"{{{base}, "origin": "https://example.com/a", "origin_version": "1"}}"#),
                true
            )),
            [
                ("origin".to_string(), "unexpected_field"),
                ("origin_version".to_string(), "unexpected_field"),
            ]
        );
        assert_eq!(
            codes(parse_input(
                "-",
                &format!(
                    r#"{{{base}, "origin": "https://example.com/a", "origin_version": "1", "origin_file": "https://example.com/b", "origin_file_version": " "}}"#
                ),
                false
            )),
            [
                ("origin_file".to_string(), "unexpected_field"),
                ("origin_file_version".to_string(), "invalid_value"),
                ("origin_file_version".to_string(), "unexpected_field"),
            ]
        );
    }

    #[test]
    fn 빠지거나_틀린_항목을_모두_알려_준다() {
        let text = r#"{"title": "회의", "slug": "Retry", "kind": "memo", "occurred_at": "2026-11-3", "extra": 1}"#;
        let Err(LoreError::InvalidInput { problems }) = parse_input("-", text, false) else {
            panic!("InvalidInput이 아니다");
        };
        let found: Vec<(&str, &str)> = problems
            .iter()
            .map(|p| (p.field.as_deref().unwrap_or(""), p.code))
            .collect();
        assert_eq!(
            found,
            [
                ("channel", "missing_field"),
                ("extra", "unknown_field"),
                ("kind", "invalid_value"),
                ("occurred_at", "invalid_value"),
                ("origin", "missing_field"),
                ("origin_version", "missing_field"),
                ("slug", "invalid_value"),
            ]
        );
    }

    #[test]
    fn 본문은_빠져도_된다() {
        let text = r#"{"title": "계약 검토", "slug": "contract", "kind": "client-doc", "channel": "contracts",
            "origin": "https://drive.google.com/x", "origin_version": "v3", "occurred_at": "2026-11-03"}"#;
        assert_eq!(parse_input("-", text, false).unwrap().body, "");
    }
}
