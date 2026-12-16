//! 가짜 `curl`로 `lore update`가 실행 파일과 프로젝트를 맞추는 과정을 확인한다.
//!
//! 네트워크를 쓰지 않는다. `PATH` 맨 앞의 가짜 `curl`이 임시 폴더의 파일로 응답하고,
//! 임시 폴더에 복사한 lore를 실행하므로 이 컴퓨터에 설치된 lore는 건드리지 않는다.

#![cfg(unix)]

mod common;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use common::{git, json};
use lore::install::{WORKFLOW_FILE, installed_workflow};
use lore::source::sha256_hex;
use serde_json::{Value, json};
use tempfile::TempDir;

const CURRENT: &str = env!("CARGO_PKG_VERSION");
/// 워크플로를 자기 표시로 바꾸고 받은 인자를 적는 새 버전의 lore.
const NEW_LORE: &str = r#"#!/bin/sh
echo "$*" >> "$LORE_TEST_LOG"
case "$*" in
  --version) echo '{"ok":true,"version":"9.9.9"}' ;;
  *--dry-run*) echo '{"ok":true,"files":[{"path":".github/workflows/lore.yml","change":"updated"}]}' ;;
  *)
    echo 'lore 9.9.9' > .github/workflows/lore.yml
    echo '{"ok":true,"files":[{"path":".github/workflows/lore.yml","change":"updated"}]}' ;;
esac
"#;
const BROKEN_LORE: &str = r#"#!/bin/sh
case "$*" in
  --version) echo '{"ok":true,"version":"9.9.9"}' ;;
  *) echo '{"ok":false,"error":{"code":"invalid_config","message":"모르는 항목"}}'; exit 1 ;;
esac
"#;

struct World {
    dir: TempDir,
}

impl World {
    /// `bin/`에 지금 lore를 복사하고, `fake/`에 가짜 `curl`을 둔다.
    fn new() -> World {
        let world = World {
            dir: TempDir::new().unwrap(),
        };
        for dir in ["bin", "fake", "web", "project"] {
            std::fs::create_dir(world.path(dir)).unwrap();
        }
        copy(
            Path::new(env!("CARGO_BIN_EXE_lore")),
            &world.path("bin/lore"),
        );
        // 마지막 인자가 주소다. `/`를 `_`로 바꾼 파일을 낸다.
        world.script(
            "fake/curl",
            r#"#!/bin/sh
for url; do :; done
file="$LORE_TEST_WEB/$(echo "${url#https://}" | tr / _)"
if [ ! -f "$file" ]; then
  echo "curl: (22) The requested URL returned error: ${LORE_TEST_STATUS:-404}" >&2
  exit 22
fi
cat "$file"
"#,
        );
        git(&world.path("project"), &["init", "-q"]);
        world
    }

    fn path(&self, path: &str) -> PathBuf {
        self.dir.path().canonicalize().unwrap().join(path)
    }

    fn read(&self, path: &str) -> String {
        std::fs::read_to_string(self.path(path)).unwrap()
    }

    fn script(&self, path: &str, text: &str) {
        let source = self.path("script.txt");
        std::fs::write(&source, text).unwrap();
        copy(&source, &self.path(path));
    }

    /// 실행 파일들을 묶어 릴리스로 올린다. 이름과 바이너리 경로를 받는다.
    fn release(&self, version: &str, latest: bool, files: &[(&str, &Path)]) -> Value {
        let target = lore::update::target().expect("릴리스를 만드는 플랫폼에서 시험한다");
        let mut assets = Vec::new();
        for (name, file) in files {
            let pack = self.path("pack");
            std::fs::create_dir_all(&pack).unwrap();
            copy(file, &pack.join(name));
            let asset = format!("{name}-{target}.tar.gz");
            let archive = self.path(&format!(
                "web/github.com_Just-gomin_lore_releases_download_v{version}_{asset}"
            ));
            let status = Command::new("tar")
                .arg("-czf")
                .arg(&archive)
                .arg("-C")
                .arg(&pack)
                .arg(name)
                .status()
                .unwrap();
            assert!(status.success());
            assets.push(json!({
                "name": asset,
                "digest": format!("sha256:{}", sha256_hex(&std::fs::read(&archive).unwrap())),
            }));
        }
        // 다른 플랫폼의 파일은 보지 않아야 한다.
        assets.push(json!({"name": "lore-other-platform.tar.gz", "digest": null}));
        let release = json!({"tag_name": format!("v{version}"), "assets": assets});
        self.publish(&format!("tags_v{version}"), &release);
        if latest {
            self.publish("latest", &release);
        }
        release
    }

    fn publish(&self, name: &str, release: &Value) {
        std::fs::write(
            self.path(&format!(
                "web/api.github.com_repos_Just-gomin_lore_releases_{name}"
            )),
            release.to_string(),
        )
        .unwrap();
    }

    fn new_lore(&self, text: &str) -> PathBuf {
        self.script("new-lore", text);
        self.path("new-lore")
    }

    fn lore(&self, args: &[&str]) -> Output {
        let path = std::env::join_paths(
            std::iter::once(self.path("fake"))
                .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
        )
        .unwrap();
        Command::new(self.path("bin/lore"))
            .current_dir(self.path("project"))
            .env("PATH", path)
            .env("LORE_TEST_WEB", self.path("web"))
            .env("LORE_TEST_LOG", self.path("log"))
            .args(args)
            .output()
            .unwrap()
    }

    fn install(&self, args: &[&str]) {
        let args: Vec<&str> = std::iter::once("install")
            .chain(args.iter().copied())
            .collect();
        assert!(self.lore(&args).status.success());
    }

    /// `bin/`에 임시 폴더가 남지 않았는지 보려고 이름을 모두 모은다.
    fn bin(&self) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(self.path("bin"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    fn lore_is_current(&self) -> bool {
        std::fs::read(self.path("bin/lore")).unwrap()
            == std::fs::read(env!("CARGO_BIN_EXE_lore")).unwrap()
    }
}

/// 실행 권한을 주어 복사한다.
///
/// 시험 프로세스가 직접 쓰면, 동시에 도는 다른 시험의 자식이 쓰기용 파일을 물려받아
/// Linux에서 실행이 `Text file busy`로 실패할 수 있어 자식 프로세스에 맡긴다.
fn copy(from: &Path, to: &Path) {
    let status = Command::new("install")
        .args(["-m", "755"])
        .arg(from)
        .arg(to)
        .status()
        .unwrap();
    assert!(status.success());
}

fn workflow_of(version: &str) -> String {
    let text = installed_workflow();
    let (_, body) = text.split_once('\n').unwrap();
    let body = body.replace(
        &format!("LORE_VERSION: \"{CURRENT}\""),
        &format!("LORE_VERSION: \"{version}\""),
    );
    format!("# lore-hash: {}\n{body}", sha256_hex(body.as_bytes()))
}

#[test]
fn 최신_릴리스로_있는_실행_파일만_바꾸고_새_lore로_프로젝트를_맞춘다() {
    let world = World::new();
    world.install(&[]);
    world.script("bin/lore-connector-git", "옛 커넥터\n");
    world.script("connector", "새 커넥터\n");
    let connector = world.path("connector");
    let new = world.new_lore(NEW_LORE);
    world.release(
        "9.9.9",
        true,
        &[
            ("lore", &new),
            ("lore-connector-git", &connector),
            ("lore-extractor-xlsx", &connector),
        ],
    );

    let report = json(&world.lore(&["update"]));
    assert_eq!(
        report,
        json!({
            "ok": true,
            "dry_run": false,
            "from": CURRENT,
            "to": "9.9.9",
            "executables": [
                {"path": world.path("bin/lore"), "change": "updated"},
                {"path": world.path("bin/lore-connector-git"), "change": "updated"},
            ],
            "not_installed": ["lore-extractor-xlsx"],
            "project": {
                "root": world.path("project"),
                "files": [{"path": WORKFLOW_FILE, "change": "updated"}],
            },
        })
    );
    assert_eq!(world.read("bin/lore"), NEW_LORE);
    assert_eq!(world.read("bin/lore-connector-git"), "새 커넥터\n");
    assert_eq!(world.bin(), ["lore", "lore-connector-git"]);
    assert_eq!(
        world.read("project/.github/workflows/lore.yml"),
        "lore 9.9.9\n"
    );
    assert_eq!(world.read("log"), "--version\ninstall --dry-run\ninstall\n");
}

#[test]
fn 실행_파일이_최신이면_낡은_프로젝트만_맞추고_다시_실행하면_그대로다() {
    let world = World::new();
    world.install(&[]);
    let workflow = world.path("project/.github/workflows/lore.yml");
    std::fs::write(&workflow, workflow_of("0.0.1")).unwrap();
    world.release(
        CURRENT,
        true,
        &[("lore", Path::new(env!("CARGO_BIN_EXE_lore")))],
    );

    let changed = |report: &Value| -> Vec<String> {
        report["project"]["files"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|file| file["change"] != "unchanged")
            .map(|file| file["path"].as_str().unwrap().to_string())
            .collect()
    };
    let report = json(&world.lore(&["update"]));
    assert_eq!(report["executables"][0]["change"], "unchanged");
    assert_eq!(changed(&report), [WORKFLOW_FILE]);
    assert_eq!(
        std::fs::read_to_string(&workflow).unwrap(),
        installed_workflow()
    );

    let again = json(&world.lore(&["update"]));
    assert!(changed(&again).is_empty(), "{again}");
}

#[test]
fn dry_run은_바뀔_것만_내고_아무것도_바꾸지_않는다() {
    let world = World::new();
    world.install(&[]);
    let new = world.new_lore(NEW_LORE);
    world.release("9.9.9", true, &[("lore", &new)]);

    let report = json(&world.lore(&["update", "--dry-run"]));
    assert_eq!(report["dry_run"], true);
    assert_eq!(report["executables"][0]["change"], "updated");
    assert_eq!(report["project"]["files"][0]["change"], "updated");
    assert!(world.lore_is_current());
    assert_eq!(
        world.read("project/.github/workflows/lore.yml"),
        installed_workflow()
    );
    assert_eq!(world.read("log"), "--version\ninstall --dry-run\n");
}

#[test]
fn version으로_지정한_릴리스를_받는다() {
    let world = World::new();
    let new = world.new_lore(NEW_LORE);
    world.release(
        "0.0.1",
        true,
        &[("lore", Path::new(env!("CARGO_BIN_EXE_lore")))],
    );
    world.release("9.9.9", false, &[("lore", &new)]);

    // 최신 릴리스보다 높은 개발 빌드는 버전을 지정하지 않으면 낮추지 않는다.
    let ahead = json(&world.lore(&["update"]));
    assert_eq!(ahead["error"]["code"], "update");
    assert!(world.lore_is_current());

    let report = json(&world.lore(&["update", "--version", "v9.9.9"]));
    assert_eq!(report["to"], "9.9.9");
    assert_eq!(world.read("bin/lore"), NEW_LORE);
}

#[test]
fn lore가_설치되지_않은_프로젝트에는_아무것도_만들지_않는다() {
    let world = World::new();
    let new = world.new_lore(NEW_LORE);
    world.release("9.9.9", true, &[("lore", &new)]);
    let report = json(&world.lore(&["update"]));
    assert_eq!(report["project"], Value::Null);
    assert_eq!(world.read("log"), "--version\n");
    assert!(!world.path("project/AGENTS.md").exists());
}

#[test]
fn 끈_스킬과_워크플로를_되살리지_않는다() {
    let world = World::new();
    world.install(&["--no-skills", "--no-ci"]);
    world.release(
        CURRENT,
        true,
        &[("lore", Path::new(env!("CARGO_BIN_EXE_lore")))],
    );
    assert!(world.lore(&["update"]).status.success());
    assert!(!world.path("project/.claude").exists());
    assert!(!world.path("project/.github").exists());
}

#[test]
fn 심볼릭_링크로_실행하면_가리키는_파일을_바꾼다() {
    let world = World::new();
    let new = world.new_lore(NEW_LORE);
    world.release("9.9.9", true, &[("lore", &new)]);
    std::fs::create_dir(world.path("real")).unwrap();
    std::fs::rename(world.path("bin/lore"), world.path("real/lore")).unwrap();
    std::os::unix::fs::symlink(world.path("real/lore"), world.path("bin/lore")).unwrap();

    assert!(world.lore(&["update"]).status.success());
    assert!(world.path("bin").join("lore").is_symlink());
    assert_eq!(world.read("real/lore"), NEW_LORE);
}

#[test]
fn 실패하면_실행_파일도_프로젝트도_바꾸지_않는다() {
    let world = World::new();
    world.install(&[]);
    let fails = |args: &[&str], code: &str, message: &str| {
        let output = world.lore(args);
        assert_eq!(output.status.code(), Some(1));
        let error = json(&output)["error"].clone();
        assert_eq!(error["code"], code, "{error}");
        assert!(error.to_string().contains(message), "{error}");
        assert!(world.lore_is_current());
        assert_eq!(world.bin(), ["lore"]);
        assert_eq!(
            world.read("project/.github/workflows/lore.yml"),
            installed_workflow()
        );
    };

    // 없는 릴리스
    fails(
        &["update", "--version", "9.9.8"],
        "update",
        "9.9.8 릴리스가 없습니다",
    );

    // 해시가 다른 파일
    let new = world.new_lore(NEW_LORE);
    let mut release = world.release("9.9.9", true, &[("lore", &new)]);
    release["assets"][0]["digest"] = json!("sha256:00");
    world.publish("latest", &release);
    fails(&["update"], "update", "SHA-256");

    // 해시가 없는 릴리스
    release["assets"][0]["digest"] = Value::Null;
    world.publish("latest", &release);
    fails(&["update"], "update", "SHA-256이 없습니다");

    // 이 플랫폼의 lore가 없는 릴리스
    release["assets"] = json!([]);
    world.publish("latest", &release);
    fails(&["update"], "update", "릴리스에 lore-");

    // 태그와 버전이 다른 실행 파일
    world.release("9.9.10", true, &[("lore", &new)]);
    fails(&["update"], "update", "9.9.10가 아닙니다");

    // 새 lore의 install이 실패하는 프로젝트
    let broken = world.new_lore(BROKEN_LORE);
    world.release("9.9.9", true, &[("lore", &broken)]);
    fails(&["update"], "update", "invalid_config");

    // 표식이 깨진 안내문
    std::fs::write(world.path("project/AGENTS.md"), "<!-- lore:begin v1 -->\n").unwrap();
    fails(&["update"], "broken_marker", "AGENTS.md");
}

#[test]
fn 링크인_커넥터는_가리키는_파일을_바꾼다() {
    let world = World::new();
    let new = world.new_lore(NEW_LORE);
    world.script("connector", "새 커넥터\n");
    world.release(
        "9.9.9",
        true,
        &[
            ("lore", &new),
            ("lore-connector-git", &world.path("connector")),
        ],
    );
    std::fs::create_dir(world.path("real")).unwrap();
    world.script("real/lore-connector-git", "옛 커넥터\n");
    std::os::unix::fs::symlink(
        world.path("real/lore-connector-git"),
        world.path("bin/lore-connector-git"),
    )
    .unwrap();

    assert!(world.lore(&["update"]).status.success());
    assert!(world.path("bin/lore-connector-git").is_symlink());
    assert_eq!(world.read("real/lore-connector-git"), "새 커넥터\n");
    assert_eq!(std::fs::read_dir(world.path("real")).unwrap().count(), 1);
}

#[test]
fn 실행_파일을_바꾼_뒤_실패하면_바뀐_것을_알린다() {
    let world = World::new();
    world.install(&[]);
    // 미리 보기는 되지만 실제 설치는 실패하는 lore
    let new = world.new_lore(
        r#"#!/bin/sh
case "$*" in
  --version) echo '{"ok":true,"version":"9.9.9"}' ;;
  *--dry-run*) echo '{"ok":true,"files":[]}' ;;
  *) echo '{"ok":false,"error":{"code":"io","message":"쓸 수 없음"}}'; exit 1 ;;
esac
"#,
    );
    world.release("9.9.9", true, &[("lore", &new)]);

    let output = world.lore(&["update"]);
    assert_eq!(output.status.code(), Some(1));
    let message = json(&output)["error"]["message"].to_string();
    assert!(message.contains("쓸 수 없음"), "{message}");
    assert!(message.contains("이미 바꾼 실행 파일"), "{message}");
    assert!(message.contains("bin/lore"), "{message}");
    assert!(!world.lore_is_current());
}

#[test]
fn api_호출_한도를_넘으면_다시_실행할_때를_알린다() {
    let world = World::new();
    let path = std::env::join_paths(
        std::iter::once(world.path("fake"))
            .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    )
    .unwrap();
    let output = Command::new(world.path("bin/lore"))
        .current_dir(world.path("project"))
        .env("PATH", path)
        .env("LORE_TEST_WEB", world.path("web"))
        .env("LORE_TEST_STATUS", "403")
        .arg("update")
        .output()
        .unwrap();
    let error = json(&output)["error"].clone();
    assert_eq!(error["code"], "update");
    assert!(error.to_string().contains("60번"), "{error}");
}
