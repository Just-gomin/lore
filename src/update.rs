//! `lore update`: 로컬 실행 파일과 현재 프로젝트를 릴리스 버전에 맞춘다.
//!
//! 코어에서 네트워크를 쓰는 유일한 곳이다. HTTP 라이브러리 없이 `curl`을 자식 프로세스로 부르고,
//! 공개 레포의 릴리스를 로그인 없이 받는다.
//! 템플릿과 버전은 바이너리에 들어 있으므로, 프로젝트는 내려받은 새 lore의 `install`로 맞춘다.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::LoreError;
use crate::install::{self, Change, Parts, RELEASE_REPO};
use crate::source::sha256_hex;
use crate::why::display_width;

const CURRENT: &str = env!("CARGO_PKG_VERSION");
const LORE: &str = "lore";

/// 갱신 결과. JSON 출력이 된다.
#[derive(Debug, Serialize)]
pub struct UpdateReport {
    pub dry_run: bool,
    /// 실행 중인 lore의 버전.
    pub from: String,
    /// 맞춘 릴리스의 버전.
    pub to: String,
    pub executables: Vec<Executable>,
    /// 릴리스에는 있지만 `lore`와 같은 폴더에 없는 실행 파일. 새로 설치하지 않는다.
    pub not_installed: Vec<String>,
    /// 현재 폴더의 프로젝트에 lore가 설치되지 않았으면 없다.
    pub project: Option<Project>,
}

#[derive(Debug, Serialize)]
pub struct Executable {
    pub path: String,
    pub change: Change,
}

#[derive(Debug, Serialize)]
pub struct Project {
    pub root: String,
    pub files: Vec<ProjectFile>,
}

/// 새 lore의 `install`이 낸 항목. 새 버전이 모르는 `change`를 낼 수 있어 글자 그대로 옮긴다.
#[derive(Debug, Serialize, Deserialize)]
pub struct ProjectFile {
    pub path: String,
    pub change: String,
}

#[derive(Debug, Deserialize)]
struct Release {
    tag_name: String,
    assets: Vec<Asset>,
}

#[derive(Debug, Deserialize)]
struct Asset {
    name: String,
    /// GitHub이 계산한 `sha256:<16진수>`. 없으면 확인할 수 없으므로 받지 않는다.
    digest: Option<String>,
}

/// 내려받아 풀어 둔 실행 파일과 그것이 들어갈 자리.
struct Staged {
    target: PathBuf,
    file: PathBuf,
    change: Change,
}

fn failed(message: impl Into<String>) -> LoreError {
    LoreError::Update {
        message: message.into(),
    }
}

fn io_error(path: &Path, error: std::io::Error) -> LoreError {
    LoreError::Io {
        path: path.display().to_string(),
        message: error.to_string(),
    }
}

/// `X.Y.Z`를 견줄 수 있는 값으로 바꾼다. 앞의 `v`는 떼고 읽는다.
pub fn parse_version(text: &str) -> Option<(u64, u64, u64)> {
    let mut parts = text.strip_prefix('v').unwrap_or(text).split('.');
    let mut number = || {
        parts
            .next()
            .filter(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
            .and_then(|part| part.parse().ok())
    };
    let version = (number()?, number()?, number()?);
    parts.next().is_none().then_some(version)
}

/// 릴리스에 올라온 파일 이름에 쓰는 이 컴퓨터의 타깃. 릴리스를 만들지 않는 플랫폼이면 `None`이다.
pub fn target() -> Option<&'static str> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("macos", "aarch64") => Some("aarch64-apple-darwin"),
        ("linux", "x86_64") => Some("x86_64-unknown-linux-gnu"),
        _ => None,
    }
}

pub fn update(cwd: &Path, version: Option<&str>, dry_run: bool) -> Result<UpdateReport, LoreError> {
    let target = target().ok_or_else(|| {
        failed(format!(
            "이 플랫폼({} {})용 릴리스가 없습니다.",
            std::env::consts::OS,
            std::env::consts::ARCH
        ))
    })?;
    // 심볼릭 링크로 실행했으면 링크가 아니라 가리키는 파일을 바꾼다.
    let lore = std::env::current_exe()
        .and_then(|path| path.canonicalize())
        .map_err(|error| failed(format!("실행 중인 lore의 경로를 찾지 못했습니다: {error}")))?;
    let bin_dir = lore
        .parent()
        .ok_or_else(|| failed("실행 중인 lore의 폴더를 찾지 못했습니다."))?;
    // 표식이 깨진 프로젝트면 내려받기 전에 멈춘다.
    let installed = install::installed_parts(cwd)?;

    let release = find_release(version)?;
    let to = release
        .tag_name
        .strip_prefix('v')
        .unwrap_or(&release.tag_name)
        .to_string();
    let latest = parse_version(&to).ok_or_else(|| {
        failed(format!(
            "릴리스 태그 '{}'를 읽지 못했습니다.",
            release.tag_name
        ))
    })?;
    if version.is_none() && parse_version(CURRENT).is_some_and(|current| current > latest) {
        return Err(failed(format!(
            "지금 lore({CURRENT})가 최신 릴리스({to})보다 높습니다. 낮추려면 --version {to}을 주세요."
        )));
    }

    // 이름을 바꾸는 것만으로 갈아 끼우려면 실행 파일과 같은 파일 시스템이어야 한다.
    let mut builder = tempfile::Builder::new();
    builder.prefix(".lore-update-");
    let (stage, stage_parent) = if dry_run {
        (builder.tempdir(), std::env::temp_dir())
    } else {
        (builder.tempdir_in(bin_dir), bin_dir.to_path_buf())
    };
    let stage = stage.map_err(|error| io_error(&stage_parent, error))?;

    let suffix = format!("-{target}.tar.gz");
    let mut staged = Vec::new();
    let mut not_installed = Vec::new();
    let mut new_lore = None;
    for asset in &release.assets {
        let Some(name) = asset.name.strip_suffix(&suffix) else {
            continue;
        };
        // 이름을 경로에 이어 붙이므로 파일 이름 하나인지 본다.
        if !is_executable_name(name) {
            return Err(failed(format!("릴리스의 파일 이름 '{name}'이 이상합니다.")));
        }
        let path = if name == LORE {
            lore.clone()
        } else {
            bin_dir.join(name)
        };
        if !path.is_file() {
            not_installed.push(name.to_string());
            continue;
        }
        let path = path
            .canonicalize()
            .map_err(|error| io_error(&path, error))?;
        let file = fetch(&release.tag_name, asset, name, stage.path())?;
        let change = if read(&file)? == read(&path)? {
            Change::Unchanged
        } else {
            Change::Updated
        };
        if name == LORE {
            new_lore = Some(file.clone());
        }
        staged.push(Staged {
            target: path,
            file,
            change,
        });
    }
    let new_lore = new_lore.ok_or_else(|| {
        failed(format!(
            "{} 릴리스에 {LORE}{suffix}가 없습니다.",
            release.tag_name
        ))
    })?;
    check_version(&new_lore, &to)?;
    not_installed.sort();
    // lore를 마지막에 바꾼다.
    staged.sort_by_key(|item| (item.target == lore, item.target.clone()));

    // 실행 파일을 바꾸기 전에 프로젝트를 맞출 수 있는지 새 lore로 먼저 확인한다.
    let mut project = installed
        .as_ref()
        .map(|(root, parts)| run_install(&new_lore, root, *parts, true))
        .transpose()?;

    if !dry_run {
        let mut replaced = Vec::new();
        for item in staged.iter().filter(|item| item.change == Change::Updated) {
            replace(&item.file, &item.target).map_err(|error| after_replace(error, &replaced))?;
            replaced.push(item.target.display().to_string());
        }
        if let Some((root, parts)) = &installed {
            project = Some(
                run_install(&lore, root, *parts, false)
                    .map_err(|error| after_replace(error, &replaced))?,
            );
        }
    }

    Ok(UpdateReport {
        dry_run,
        from: CURRENT.to_string(),
        to,
        executables: staged
            .into_iter()
            .rev()
            .map(|item| Executable {
                path: item.target.display().to_string(),
                change: item.change,
            })
            .collect(),
        not_installed,
        project,
    })
}

/// 이름을 바꿔 갈아 끼운다. 실행 중인 파일도 안전하게 바뀐다.
///
/// 링크가 가리키는 파일이 다른 파일 시스템에 있을 수 있어, 폴더가 다르면 그 폴더에 복사한 뒤 바꾼다.
fn replace(file: &Path, target: &Path) -> Result<(), LoreError> {
    let error = |error| io_error(target, error);
    let dir = target.parent().unwrap_or(target);
    if file.parent().and_then(Path::parent) == Some(dir) {
        return std::fs::rename(file, target).map_err(error);
    }
    let stage = tempfile::Builder::new()
        .prefix(".lore-update-")
        .tempdir_in(dir)
        .map_err(error)?;
    let copy = stage.path().join("new");
    std::fs::copy(file, &copy).map_err(error)?;
    std::fs::rename(&copy, target).map_err(error)
}

/// 일부를 이미 바꾼 뒤의 실패. 무엇이 바뀌었는지와 다시 실행하면 된다는 것을 알린다.
fn after_replace(error: LoreError, replaced: &[String]) -> LoreError {
    if replaced.is_empty() {
        return error;
    }
    failed(format!(
        "{error}\n이미 바꾼 실행 파일: {}. 원인을 고친 뒤 lore update를 다시 실행하면 나머지를 맞춥니다.",
        replaced.join(", ")
    ))
}

fn is_executable_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

fn read(path: &Path) -> Result<Vec<u8>, LoreError> {
    std::fs::read(path).map_err(|error| io_error(path, error))
}

/// 로그인 없이 HTTPS로 받는다. 넘겨받은 주소(redirect)도 HTTPS만 따라간다.
fn download(url: &str) -> Result<Vec<u8>, LoreError> {
    let output = Command::new("curl")
        .args(["--fail", "--silent", "--show-error", "--location"])
        .args(["--proto", "=https", "--proto-redir", "=https"])
        .args(["--connect-timeout", "15", "--retry", "2"])
        .arg(url)
        .output()
        .map_err(|error| failed(format!("curl을 실행하지 못했습니다: {error}")))?;
    if output.status.success() {
        Ok(output.stdout)
    } else {
        Err(failed(format!(
            "{url}을 받지 못했습니다. {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )))
    }
}

/// curl이 적은 HTTP 상태인지. 종료 코드는 curl 버전과 HTTP 버전에 따라 달라 문구로 본다.
fn is_status(message: &str, status: &str) -> bool {
    message.contains(&format!("returned error: {status}"))
}

fn find_release(version: Option<&str>) -> Result<Release, LoreError> {
    let releases = format!("https://api.github.com/repos/{RELEASE_REPO}/releases");
    let url = match version {
        Some(version) => format!(
            "{releases}/tags/v{}",
            version.strip_prefix('v').unwrap_or(version)
        ),
        // 초안과 시험판은 나오지 않는다.
        None => format!("{releases}/latest"),
    };
    let json = download(&url).map_err(|error| match (version, error) {
        (Some(version), LoreError::Update { message }) if is_status(&message, "404") => {
            failed(format!("{version} 릴리스가 없습니다."))
        }
        (_, LoreError::Update { message })
            if is_status(&message, "403") || is_status(&message, "429") =>
        {
            failed(format!(
                "{message}\n로그인 없이 부르는 GitHub API는 IP마다 한 시간에 60번까지입니다. 한도를 넘었으면 한 시간 안에 풀리니 나중에 다시 실행하세요."
            ))
        }
        (_, error) => error,
    })?;
    serde_json::from_slice(&json)
        .map_err(|error| failed(format!("릴리스 정보를 읽지 못했습니다: {error}")))
}

/// 릴리스 파일을 내려받아 해시를 확인하고 푼다. 풀어 놓은 실행 파일의 경로를 돌려준다.
fn fetch(tag: &str, asset: &Asset, name: &str, stage: &Path) -> Result<PathBuf, LoreError> {
    // API 호출 한도에 들지 않는 내려받기 주소를 쓴다.
    let bytes = download(&format!(
        "https://github.com/{RELEASE_REPO}/releases/download/{tag}/{}",
        asset.name
    ))?;
    let expected = asset
        .digest
        .as_deref()
        .and_then(|digest| digest.strip_prefix("sha256:"))
        .ok_or_else(|| failed(format!("릴리스에 {}의 SHA-256이 없습니다.", asset.name)))?;
    if sha256_hex(&bytes) != expected {
        return Err(failed(format!(
            "내려받은 {}의 SHA-256이 릴리스와 다릅니다.",
            asset.name
        )));
    }
    let archive = stage.join(&asset.name);
    std::fs::write(&archive, bytes).map_err(|error| io_error(&archive, error))?;
    let output = Command::new("tar")
        // root로 실행해도 묶을 때의 소유자를 되살리지 않는다.
        .arg("-o")
        .arg("-xzf")
        .arg(&archive)
        .arg("-C")
        .arg(stage)
        .arg(name)
        .output()
        .map_err(|error| failed(format!("tar를 실행하지 못했습니다: {error}")))?;
    if !output.status.success() {
        return Err(failed(format!(
            "{}을 풀지 못했습니다: {}",
            asset.name,
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }
    Ok(stage.join(name))
}

/// 내려받은 lore가 이 컴퓨터에서 돌고 릴리스와 같은 버전인지 본다.
fn check_version(lore: &Path, expected: &str) -> Result<(), LoreError> {
    let json = run_lore(lore, &["--version"], None)?;
    match json["version"].as_str() {
        Some(version) if version == expected => Ok(()),
        _ => Err(failed(format!(
            "내려받은 lore의 버전이 {expected}가 아닙니다: {json}"
        ))),
    }
}

fn run_install(
    lore: &Path,
    root: &Path,
    parts: Parts,
    dry_run: bool,
) -> Result<Project, LoreError> {
    let mut args = vec!["install"];
    if dry_run {
        args.push("--dry-run");
    }
    if !parts.skills {
        args.push("--no-skills");
    }
    if !parts.ci {
        args.push("--no-ci");
    }
    let mut json = run_lore(lore, &args, Some(root))?;
    let files = serde_json::from_value(json["files"].take())
        .map_err(|error| failed(format!("새 lore의 install 결과를 읽지 못했습니다: {error}")))?;
    Ok(Project {
        root: root.display().to_string(),
        files,
    })
}

/// lore를 자식 프로세스로 실행하고 JSON 출력을 읽는다. `ok`가 참이 아니면 실패다.
fn run_lore(lore: &Path, args: &[&str], cwd: Option<&Path>) -> Result<Value, LoreError> {
    let shown = args.join(" ");
    let mut command = Command::new(lore);
    command.args(args);
    if let Some(cwd) = cwd {
        command.current_dir(cwd);
    }
    let output = command
        .output()
        .map_err(|error| failed(format!("새 lore를 실행하지 못했습니다: {error}")))?;
    let json: Value = serde_json::from_slice(&output.stdout).map_err(|_| {
        failed(format!(
            "새 lore의 {shown} 출력을 읽지 못했습니다: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    })?;
    if json["ok"] == true {
        Ok(json)
    } else {
        Err(failed(format!(
            "새 lore의 {shown}이 실패했습니다: {}",
            json["error"]
        )))
    }
}

/// 사람용 갱신 결과.
pub fn render(report: &UpdateReport) -> String {
    let mut text = if report.from == report.to {
        format!("lore: {}", report.to)
    } else {
        format!("lore: {} → {}", report.from, report.to)
    };
    let line = |label: &str, path: &str| {
        let pad = " ".repeat(6usize.saturating_sub(display_width(label)));
        format!("\n  {label}{pad}  {path}")
    };
    for item in &report.executables {
        text.push_str(&line(item.change.label(), &item.path));
    }
    for name in &report.not_installed {
        text.push_str(&line("없음", name));
    }
    match &report.project {
        None => {
            text.push_str("\n\n현재 폴더의 프로젝트에는 lore가 설치되지 않아 맞추지 않았습니다.")
        }
        Some(project) => {
            text.push_str(&format!("\n\n프로젝트: {}", project.root));
            for file in &project.files {
                let label = Change::from_name(&file.change)
                    .map(Change::label)
                    .unwrap_or(&file.change);
                text.push_str(&line(label, &file.path));
            }
            if project
                .files
                .iter()
                .any(|file| file.path == install::WORKFLOW_FILE && file.change == "kept")
            {
                text.push_str(&format!(
                    "\n\n{}은 사람이 고친 파일이라 남겼습니다. LORE_VERSION이 {}인지 확인하고, 다르면 손으로 맞추세요.",
                    install::WORKFLOW_FILE,
                    report.to
                ));
            }
        }
    }
    if report.dry_run {
        text.push_str("\n\n--dry-run: 아무것도 바꾸지 않았습니다.");
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 버전은_숫자로_견준다() {
        assert_eq!(parse_version("v0.10.2"), Some((0, 10, 2)));
        assert!(parse_version("0.10.0") > parse_version("0.9.9"));
        for bad in ["", "v", "1.2", "1.2.3.4", "1.2.x", "1.2.+3", "1.2.3-rc1"] {
            assert_eq!(parse_version(bad), None, "{bad}");
        }
    }

    #[test]
    fn 경로가_될_수_있는_이름은_실행_파일로_보지_않는다() {
        assert!(is_executable_name("lore-connector-git"));
        for bad in ["", "../lore", "a/b", ".."] {
            assert!(!is_executable_name(bad), "{bad}");
        }
    }

    #[test]
    fn 사람이_고친_워크플로는_손으로_맞추라고_알린다() {
        let report = UpdateReport {
            dry_run: false,
            from: "0.6.0".to_string(),
            to: "0.7.0".to_string(),
            executables: Vec::new(),
            not_installed: vec!["lore-connector-git".to_string()],
            project: Some(Project {
                root: "/p".to_string(),
                files: vec![ProjectFile {
                    path: install::WORKFLOW_FILE.to_string(),
                    change: "kept".to_string(),
                }],
            }),
        };
        let text = render(&report);
        assert!(text.starts_with("lore: 0.6.0 → 0.7.0\n"), "{text}");
        assert!(text.contains("없음    lore-connector-git"), "{text}");
        assert!(
            text.contains("남김    .github/workflows/lore.yml"),
            "{text}"
        );
        assert!(text.contains("LORE_VERSION이 0.7.0인지"), "{text}");
    }
}
