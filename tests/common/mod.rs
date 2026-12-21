//! 통합 테스트가 함께 쓰는 도우미. 고정 예제를 임시 git 레포로 복사한다.

#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

pub fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target).unwrap();
        }
    }
}

pub fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=lore", "-c", "user.email=lore@example.com"])
        .args([
            "-c",
            "commit.gpgsign=false",
            "-c",
            "init.defaultBranch=main",
        ])
        .args(args)
        .output()
        .expect("git을 실행할 수 있어야 한다");
    assert!(
        output.status.success(),
        "git {args:?} 실패: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

/// 고정 예제를 임시 폴더에 복사하고 모든 파일을 커밋한 git 레포로 만든다.
pub fn repo(name: &str) -> TempDir {
    repo_from(&fixture(name))
}

/// `examples/` 아래의 샘플 프로젝트 경로.
pub fn example(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("examples")
        .join(name)
}

/// `from` 폴더를 임시 폴더에 복사하고 모든 파일을 커밋한 git 레포로 만든다.
/// 조회가 만든 `.lore/`는 복사하지 않는다.
pub fn repo_from(from: &Path) -> TempDir {
    let dir = TempDir::new().unwrap();
    copy_dir(from, dir.path());
    let _ = std::fs::remove_dir_all(dir.path().join(".lore"));
    git(dir.path(), &["init", "-q"]);
    git(dir.path(), &["add", "-A"]);
    git(dir.path(), &["commit", "-q", "-m", "fixture"]);
    dir
}

/// `dir`에서 lore 바이너리를 실행한다.
pub fn lore_in(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_lore"))
        .current_dir(dir)
        .args(args)
        .output()
        .expect("lore 바이너리를 실행할 수 있어야 한다")
}

/// `dir`에서 lore 바이너리를 실행하고 `input`을 표준 입력으로 넘긴다.
pub fn lore_with_input(dir: &Path, args: &[&str], input: &str) -> Output {
    use std::io::Write;
    use std::process::Stdio;

    let mut child = Command::new(env!("CARGO_BIN_EXE_lore"))
        .current_dir(dir)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("lore 바이너리를 실행할 수 있어야 한다");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

pub fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("표준 출력은 UTF-8이어야 한다")
}

pub fn json(output: &Output) -> serde_json::Value {
    serde_json::from_str(stdout(output).trim()).expect("표준 출력은 JSON이어야 한다")
}

/// 레포 밖 임시 폴더를 원문 폴더(`origins.dir`)로 설정하고 `github` 채널의 원문을 두게 한다. 민감 채널에도
/// 켜 두어 등급이 일반이 아니면 받지 않는지 볼 수 있게 한다. 돌려준 폴더가 살아 있는 동안 쓴다.
pub fn enable_origins(dir: &Path) -> TempDir {
    let origins = TempDir::new().unwrap();
    set_origins_dir(dir, &origins.path().display().to_string());
    origins
}

/// `enable_origins`처럼 채널을 켜고 원문 폴더를 `origins_dir`로 적는다.
pub fn set_origins_dir(dir: &Path, origins_dir: &str) {
    let file = dir.join("lore.config.yaml");
    let text = std::fs::read_to_string(&file).unwrap();
    let text = text.replace(
        "    sensitivity: normal\n",
        "    sensitivity: normal\n    originals: local\n",
    );
    let text = text.replace(
        "    sensitivity: sensitive\n",
        "    sensitivity: sensitive\n    originals: local\n",
    );
    assert!(text.contains("originals: local"));
    std::fs::write(
        file,
        format!(
            "{text}\norigins:\n  dir: {origins_dir}\n  fallback: https://drive.google.com/drive/folders/originals\n  max_bytes: 200\n"
        ),
    )
    .unwrap();
}
