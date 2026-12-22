# 작업 지시서: lore update

릴리스한 lore로 로컬 실행 파일과 프로젝트를 한 번에 맞추는 `lore update` 명령의 작업 지시서입니다. 설계의 이유는 [기획서](plan.md)에 있고, 여기에는 범위, 동작 순서, 완료 기준을 적습니다. 기획서와 이 문서가 다르면 기획서가 맞습니다.

로드맵 단계에 들지 않는 작업입니다. 릴리스마다 버전을 손으로 맞추는 일이 불편해 사람이 요청했습니다(사람이 정함).

## 목표

v0.6.0을 릴리스한 뒤 손으로 한 일은 두 가지입니다.

1. 로컬의 `lore`가 0.5.0으로 남아 있어 릴리스에서 새로 받아야 했습니다.
2. 블로그에서 `lore install`을 다시 실행해 `.github/workflows/lore.yml`의 `LORE_VERSION`과 `lore-hash`를 맞췄습니다.

`lore update` 한 번으로 둘 다 끝나게 합니다. 실행 파일이 이미 최신이어도 다른 프로젝트에서 다시 실행하면 그 프로젝트를 맞춥니다.

## 범위

### 만드는 것

```text
lore update [--version <X.Y.Z>] [--dry-run]
```

- `--version`: 맞출 릴리스. `v0.6.0`처럼 `v`를 붙여도 됩니다. 없으면 최신 릴리스입니다. 낮은 버전도 받으므로 되돌릴 때도 씁니다.
- `--dry-run`: 아무것도 바꾸지 않고 바뀔 것만 냅니다. `install`, `uninstall`, `sync`에 같은 이름의 옵션이 있어 `--check`를 따로 만들지 않습니다. 내려받은 파일은 임시 폴더에 두었다가 지웁니다.
- 안내문(`templates/agents.md`) 첫머리의 두 문장. 처음에는 사람이 실행하는 명령이라 넣지 않았지만, 사람이 버전을 올려 달라고 했을 때 에이전트가 이 명령을 알아야 해서 0.7.0 뒤에 더했습니다(사람이 정함).

### 만들지 않는 것

- 설치되지 않은 커넥터와 추출기를 새로 설치하는 일. 쓰지 않는 실행 파일을 늘리지 않습니다. 설치되지 않은 것은 이름만 알립니다.
- 실행 파일만, 또는 프로젝트만 맞추는 옵션. 둘의 버전이 어긋나는 것이 이 명령이 없애려는 문제입니다. 프로젝트 밖에서 실행하면 실행 파일만 바꿉니다.
- 새 버전 자동 확인, 커밋과 PR 만들기.
- 스킬 변경. 버전을 올리는 일은 어느 스킬의 절차에도 들지 않습니다.

## 공통 규칙

- **네트워크**: 코어에서 네트워크를 쓰는 명령은 `update` 하나입니다. HTTP 라이브러리를 넣지 않고 `curl`을 자식 프로세스로 부릅니다. lore 레포가 공개되어 있어 GitHub 로그인이나 토큰 없이 HTTPS로 받습니다. 로그인 없는 GitHub API는 IP마다 한 시간에 60번까지인데, 실행할 때마다 릴리스 조회에 한 번만 부르고 파일은 한도에 들지 않는 내려받기 주소에서 받습니다. 레포를 비공개로 바꾸면 인증을 더해야 합니다. 압축은 `tar`로 풉니다.
- **install은 새 lore가 실행**: 템플릿과 버전은 바이너리에 들어 있습니다. 실행 중인 옛 lore가 `install`을 하면 옛 버전을 다시 쓰므로, 내려받은 lore를 자식 프로세스로 불러 `install`을 실행합니다.
- **워크플로만 고치지 않음**: 새 버전의 `lore check`는 안내문이 자기 버전과 같은지 봅니다. `LORE_VERSION`만 올리면 안내문이 바뀐 릴리스에서 CI가 실패하므로 `install` 전체를 실행합니다.
- **끈 것은 되살리지 않음**: 워크플로가 없는 프로젝트에는 `--no-ci`, lore 스킬이 하나도 없는 프로젝트에는 `--no-skills`를 붙입니다.
- **사람이 고친 파일**: `install`의 규칙 그대로 남기고 `kept`로 냅니다. 워크플로가 `kept`면 `LORE_VERSION`이 바뀌지 않은 것이므로 사람용 텍스트에서 버전을 확인하라고 알립니다.

## 동작 순서

1. 릴리스를 조회합니다. `--version` 없이 실행했는데 지금 lore가 최신 릴리스보다 높으면(릴리스 전의 개발 빌드) 실패합니다. 그대로 두면 워크플로가 없는 릴리스를 가리키게 되기 때문입니다.
2. 바꿀 실행 파일을 정합니다. 실행 중인 `lore`와, 같은 폴더에 있는 파일 중 릴리스에 이 플랫폼용으로 올라온 것(`<이름>-<타깃>.tar.gz`)입니다. 이름을 코드에 적지 않아 커넥터가 늘어도 고칠 것이 없습니다. 심볼릭 링크는 그대로 두고 가리키는 파일을 바꿉니다. `lore`가 링크면 "같은 폴더"는 실제 파일이 있는 폴더입니다.
3. 프로젝트에 lore가 설치돼 있는지 봅니다. `AGENTS.md`에 lore 구간이 있으면 설치된 것입니다.
4. 실행 파일을 임시 폴더에 내려받아 릴리스가 적은 SHA-256과 비교하고 풉니다. 릴리스에 SHA-256이 없으면 받지 않습니다. 새 lore의 버전이 릴리스와 같은지 실행해 확인합니다.
5. 새 lore로 `install --dry-run`을 실행합니다. 실패하면 아무것도 바꾸지 않고 멈춥니다.
6. `--dry-run`이면 여기서 끝냅니다.
7. 내용이 다른 실행 파일만 이름 바꾸기(rename)로 갈아 끼웁니다. `lore`를 마지막에 바꿉니다. 중간에 실패해도 다시 실행하면 남은 것을 마저 바꿉니다.
8. 새 lore로 `install`을 실행합니다. 7번이나 8번에서 실패하면 이미 바꾼 실행 파일을 오류에 적습니다.

실행 파일은 버전이 아니라 내용으로 비교합니다. 추출기는 `--version`을 받지 않아 설치된 버전을 물을 수 없기 때문입니다.

## 출력

```json
{"ok":true,"dry_run":false,"from":"0.6.0","to":"0.7.0","executables":[{"path":"/home/me/.local/bin/lore","change":"updated"}],"not_installed":["lore-connector-git"],"project":{"root":"/home/me/blog","files":[{"path":".github/workflows/lore.yml","change":"updated"}]}}
```

- `from`은 실행 중인 lore의 버전입니다.
- `project.files`는 `lore install`의 `files` 그대로입니다. lore가 설치되지 않은 곳이면 `project`는 `null`입니다.
- 실패하면 오류 코드는 `update`입니다. `AGENTS.md`의 표식이 깨졌으면 `install`과 같은 `broken_marker`입니다.

## 완료 기준

테스트는 네트워크를 쓰지 않습니다. `PATH` 앞에 가짜 `curl`을 두고, 임시 폴더에 복사한 lore를 실행합니다. 다음을 확인합니다.

- [x] 최신 릴리스로 설치된 실행 파일만 바꾸고, 새 lore로 프로젝트를 맞춥니다.
- [x] 이미 최신이면 바뀌는 것이 없고, 프로젝트만 낡았으면 프로젝트만 맞춥니다.
- [x] `--dry-run`은 실행 파일과 프로젝트를 바꾸지 않습니다.
- [x] `--version`으로 지정한 릴리스를 받습니다.
- [x] 끈 스킬과 워크플로를 되살리지 않습니다.
- [x] 릴리스가 없거나, 해시가 다르거나, 새 lore의 `install --dry-run`이 실패하면 아무것도 바꾸지 않습니다.
- [x] API 호출 한도를 넘으면 나중에 다시 실행하라고 알립니다.
- [x] 실행 파일을 바꾼 뒤에 실패하면 무엇이 바뀌었는지 알립니다.

## 릴리스 뒤에 할 일

- [x] 이 명령이 든 버전을 릴리스합니다. 0.6.0에는 `update`가 없으므로 그 버전까지는 손으로 한 번 더 올려야 합니다.
- [x] 그다음 릴리스에서 Mac과 블로그를 `lore update`로 맞추고 결과를 여기에 적습니다.

0.9.0 이후로는 버전별 확인 기록을 여기에 더 쓰지 않습니다. 버전마다 바뀐 점과 올릴 때 주의할 점은 [`CHANGELOG.md`](../../CHANGELOG.md)를 봅니다.

### 0.7.0 확인 기록

0.7.0을 릴리스(lore #64, `v0.7.0`)했습니다. 0.6.0 이후 들어간 것은 `lore update`(#63)와 문서(#61, #62)입니다. 릴리스에 바이너리 열두 개(코어, 커넥터 둘, 추출기 셋, 각 두 타깃)가 올라갔습니다.

- **Mac의 실행 파일은 손으로 바꿨습니다.** `~/.local/bin/lore`가 `update`가 없는 0.5.0이었기 때문입니다. 릴리스의 `lore-aarch64-apple-darwin.tar.gz`를 받아 SHA-256이 릴리스에 적힌 값과 같은지 본 뒤 교체했고, `lore --version`이 0.7.0입니다. 그 폴더에 없던 커넥터와 추출기는 설치하지 않았습니다.
- **블로그만 `lore update`로 맞췄습니다(블로그 #46).** 바뀐 파일은 `.github/workflows/lore.yml` 하나이고, `LORE_VERSION`(0.6.0 → 0.7.0)과 `lore-hash` 두 줄입니다. `--dry-run`이 낸 바뀔 파일과 같았고, 한 번 더 실행하면 바뀌는 파일이 없습니다. 블로그 PR의 CI에서 0.7.0으로 돈 `lore check`가 통과했습니다.

블로그에서 실행한 `lore update`의 출력입니다. 경로만 `~`와 `<블로그>`로 줄였습니다. 실행 파일을 먼저 바꿨으므로 `from`과 `to`가 같고 `lore`는 `unchanged`입니다.

```json
{"ok":true,"dry_run":false,"from":"0.7.0","to":"0.7.0","executables":[{"path":"~/.local/bin/lore","change":"unchanged"}],"not_installed":["lore-connector-git","lore-connector-github","lore-extractor-image","lore-extractor-markdown","lore-extractor-xlsx"],"project":{"root":"<블로그>","files":[{"path":"lore.config.yaml","change":"unchanged"},{"path":"docs/specs/","change":"unchanged"},{"path":"docs/decisions/","change":"unchanged"},{"path":"docs/incidents/","change":"unchanged"},{"path":"docs/sources/","change":"unchanged"},{"path":"AGENTS.md","change":"unchanged"},{"path":"CLAUDE.md","change":"unchanged"},{"path":".claude/skills/lore-record/SKILL.md","change":"unchanged"},{"path":".claude/skills/lore-source/SKILL.md","change":"unchanged"},{"path":".claude/skills/lore-sync/SKILL.md","change":"unchanged"},{"path":".github/workflows/lore.yml","change":"updated"}]}}
```

두 번째 할 일은 남겨 둡니다. 설치된 실행 파일을 `lore update`로 바꾸는 것은 임시 폴더에서만 확인했고, 이 Mac의 `~/.local/bin`에서는 다음 릴리스 때 처음 확인합니다.

### 0.7.1 확인 기록

0.7.1을 릴리스(lore #67, `v0.7.1`)했습니다. 0.7.0 이후 들어간 것은 안내문 변경(#66)과 문서(#65)입니다. 릴리스에 0.7.0과 같은 구성으로 바이너리 열두 개가 올라갔습니다.

블로그 폴더에서 `lore update`를 한 번 실행해 Mac의 실행 파일과 블로그를 함께 맞췄습니다. 손으로 바꾼 것은 없습니다.

- **Mac의 실행 파일을 `lore update`로 바꿨습니다.** `~/.local/bin/lore`의 `lore --version`이 실행 전 0.7.0, 실행 후 0.7.1입니다. 그 폴더에 없던 커넥터와 추출기는 설치되지 않았고 이름만 나왔습니다.
- **블로그도 같은 실행으로 맞췄습니다(블로그 #47).** 바뀐 파일은 둘입니다. `.github/workflows/lore.yml`은 `LORE_VERSION`(0.7.0 → 0.7.1)과 `lore-hash` 두 줄이고, `AGENTS.md`는 0.7.1에서 안내문이 바뀌어 lore 구간이 바뀌었습니다. 블로그 PR의 CI에서 0.7.1로 돈 `lore check`가 통과했습니다.
- 먼저 실행한 `--dry-run`은 실행 파일과 프로젝트를 바꾸지 않았고, 바뀔 것으로 낸 목록이 실제로 바뀐 것과 같았습니다. 한 번 더 실행하면 바뀌는 것이 없습니다.

블로그에서 실행한 `lore update`의 출력입니다. 경로만 `~`와 `<블로그>`로 줄였습니다.

```json
{"ok":true,"dry_run":false,"from":"0.7.0","to":"0.7.1","executables":[{"path":"~/.local/bin/lore","change":"updated"}],"not_installed":["lore-connector-git","lore-connector-github","lore-extractor-image","lore-extractor-markdown","lore-extractor-xlsx"],"project":{"root":"<블로그>","files":[{"path":"lore.config.yaml","change":"unchanged"},{"path":"docs/specs/","change":"unchanged"},{"path":"docs/decisions/","change":"unchanged"},{"path":"docs/incidents/","change":"unchanged"},{"path":"docs/sources/","change":"unchanged"},{"path":"AGENTS.md","change":"updated"},{"path":"CLAUDE.md","change":"unchanged"},{"path":".claude/skills/lore-record/SKILL.md","change":"unchanged"},{"path":".claude/skills/lore-source/SKILL.md","change":"unchanged"},{"path":".claude/skills/lore-sync/SKILL.md","change":"unchanged"},{"path":".github/workflows/lore.yml","change":"updated"}]}}
```

### 0.7.2 확인 기록

0.7.2를 릴리스(lore #70, `v0.7.2`)했습니다. 0.7.1 이후 들어간 것은 문서(#68, #69)뿐이고, `templates/`와 코드는 바뀌지 않았습니다. 릴리스에 0.7.1과 같은 구성으로 바이너리 열두 개가 올라갔습니다.

0.7.1 때처럼 블로그 폴더에서 `lore update`를 한 번 실행해 Mac의 실행 파일과 블로그를 함께 맞췄습니다. 손으로 바꾼 것은 없습니다.

- **Mac의 실행 파일**: `~/.local/bin/lore`의 `lore --version`이 실행 전 0.7.1, 실행 후 0.7.2입니다. 그 폴더에 없던 커넥터와 추출기는 설치되지 않았고 이름만 나왔습니다.
- **블로그(블로그 #48)**: 바뀐 파일은 `.github/workflows/lore.yml` 하나이고, `LORE_VERSION`(0.7.1 → 0.7.2)과 `lore-hash` 두 줄입니다. 안내문이 바뀌지 않은 릴리스라 `AGENTS.md`는 그대로입니다. 블로그 PR의 CI에서 0.7.2로 돈 `lore check`가 통과했습니다.
- 먼저 실행한 `--dry-run`은 실행 파일과 프로젝트를 바꾸지 않았고, 바뀔 것으로 낸 목록이 실제로 바뀐 것과 같았습니다. 한 번 더 실행하면 바뀌는 것이 없습니다.

블로그에서 실행한 `lore update`의 출력입니다. 경로만 `~`와 `<블로그>`로 줄였습니다.

```json
{"ok":true,"dry_run":false,"from":"0.7.1","to":"0.7.2","executables":[{"path":"~/.local/bin/lore","change":"updated"}],"not_installed":["lore-connector-git","lore-connector-github","lore-extractor-image","lore-extractor-markdown","lore-extractor-xlsx"],"project":{"root":"<블로그>","files":[{"path":"lore.config.yaml","change":"unchanged"},{"path":"docs/specs/","change":"unchanged"},{"path":"docs/decisions/","change":"unchanged"},{"path":"docs/incidents/","change":"unchanged"},{"path":"docs/sources/","change":"unchanged"},{"path":"AGENTS.md","change":"unchanged"},{"path":"CLAUDE.md","change":"unchanged"},{"path":".claude/skills/lore-record/SKILL.md","change":"unchanged"},{"path":".claude/skills/lore-source/SKILL.md","change":"unchanged"},{"path":".claude/skills/lore-sync/SKILL.md","change":"unchanged"},{"path":".github/workflows/lore.yml","change":"updated"}]}}
```

### 0.8.0 확인 기록

0.8.0을 릴리스(lore #73, `v0.8.0`)했습니다. 0.7.2 이후 들어간 것은 원본을 텍스트로 바꾼 원문을 레포에 보관하는 기능(#72)과 문서(#71)입니다. #72에서 `lore add source --attach`, 설정의 `origins`와 채널의 `originals: repo`가 생겼고, `templates/`의 안내문, 설정 템플릿, 스킬(`lore-source`, `lore-init-channels`, `lore-init-collect`)이 바뀌었습니다. 릴리스에 0.7.2와 같은 구성으로 바이너리 열두 개가 올라갔습니다.

0.7.2 때처럼 블로그 폴더에서 `lore update`를 한 번 실행해 Mac의 실행 파일과 블로그를 함께 맞췄습니다. 손으로 바꾼 것은 없습니다.

- **Mac의 실행 파일**: `~/.local/bin/lore`의 `lore --version`이 실행 전 0.7.2, 실행 후 0.8.0입니다. 그 폴더에 없던 커넥터와 추출기는 설치되지 않았고 이름만 나왔습니다.
- **블로그(블로그 #49)**: 안내문과 스킬이 바뀐 릴리스라 바뀐 파일이 셋입니다. `.github/workflows/lore.yml`은 `LORE_VERSION`(0.7.2 → 0.8.0)과 `lore-hash` 두 줄이고, `AGENTS.md`는 lore 구간이, `.claude/skills/lore-source/SKILL.md`는 스킬 본문이 바뀌었습니다. `lore-record`, `lore-sync` 스킬과 `CLAUDE.md`는 그대로입니다. 블로그 PR의 CI에서 0.8.0으로 돈 `lore check`가 통과했습니다.
- **설정은 그대로입니다.** `lore update`는 이미 있는 `lore.config.yaml`을 고치지 않으므로, 설정 템플릿에 더한 `origins` 주석 예시는 블로그에 들어가지 않았습니다. 블로그는 `origins.dir`과 `originals: repo`를 적지 않아 원본을 레포에 두지 않는 지금까지의 동작 그대로입니다. `lore init` 스킬은 블로그에 설치되어 있지 않아 목록에 나오지 않았습니다.
- 블로그의 커밋 훅이 prettier를 돌리지만 설치한 파일은 바뀌지 않았고, 커밋 뒤의 `lore check`에서 안내문 일치가 통과했습니다.
- 먼저 실행한 `--dry-run`은 실행 파일과 프로젝트를 바꾸지 않았고, 바뀔 것으로 낸 목록이 실제로 바뀐 것과 같았습니다. 한 번 더 실행하면 바뀌는 것이 없습니다.

블로그에서 실행한 `lore update`의 출력입니다. 경로만 `~`와 `<블로그>`로 줄였습니다.

```json
{"ok":true,"dry_run":false,"from":"0.7.2","to":"0.8.0","executables":[{"path":"~/.local/bin/lore","change":"updated"}],"not_installed":["lore-connector-git","lore-connector-github","lore-extractor-image","lore-extractor-markdown","lore-extractor-xlsx"],"project":{"root":"<블로그>","files":[{"path":"lore.config.yaml","change":"unchanged"},{"path":"docs/specs/","change":"unchanged"},{"path":"docs/decisions/","change":"unchanged"},{"path":"docs/incidents/","change":"unchanged"},{"path":"docs/sources/","change":"unchanged"},{"path":"AGENTS.md","change":"updated"},{"path":"CLAUDE.md","change":"unchanged"},{"path":".claude/skills/lore-record/SKILL.md","change":"unchanged"},{"path":".claude/skills/lore-source/SKILL.md","change":"updated"},{"path":".claude/skills/lore-sync/SKILL.md","change":"unchanged"},{"path":".github/workflows/lore.yml","change":"updated"}]}}
```

### 0.9.0 확인 기록

0.9.0을 릴리스(lore #76, `v0.9.0`)했습니다. 0.8.0 이후 들어간 것은 원본 저장의 후속(#75)과 문서(#74)입니다. #75에서 `lore check`에 차단 검사 "소스 노트 등급"(`sensitivity`)과 신선도 검사의 `origin_outside_dir`이 생겼고, 소스 노트 머리말에 선택 항목 `channel`이 더해졌습니다. `lore add source`는 링크 노트에 원문을 붙이고, 원문 노트를 외부 링크로 되돌리며 레포의 원문을 지울 수 있게 됐습니다. `templates/`의 안내문과 스킬(`lore-source`, `lore-init-channels`)이 바뀌었습니다. 릴리스에 0.8.0과 같은 구성으로 바이너리 열두 개가 올라갔습니다.

0.8.0 때처럼 블로그 폴더에서 `lore update`를 한 번 실행해 Mac의 실행 파일과 블로그를 함께 맞췄습니다. 손으로 바꾼 것은 없습니다.

- **Mac의 실행 파일**: `~/.local/bin/lore`의 `lore --version`이 실행 전 0.8.0, 실행 후 0.9.0입니다. 그 폴더에 없던 커넥터와 추출기는 설치되지 않았고 이름만 나왔습니다.
- **블로그(블로그 #50)**: 안내문과 스킬이 바뀐 릴리스라 바뀐 파일이 셋입니다. `.github/workflows/lore.yml`은 `LORE_VERSION`(0.8.0 → 0.9.0)과 `lore-hash` 두 줄이고, `AGENTS.md`는 lore 구간이, `.claude/skills/lore-source/SKILL.md`는 스킬 본문이 바뀌었습니다. `lore.config.yaml`, `lore-record`, `lore-sync` 스킬과 `CLAUDE.md`는 그대로입니다. 이 기록을 쓰는 시점에 블로그 #50은 올리기만 했고 아직 병합 전입니다. 블로그 PR의 CI에서 0.9.0으로 돈 `lore check`가 통과했습니다.
- **새 검사의 결과**: 블로그에서 0.9.0의 `lore check`를 돌리면 통과 6, 건너뜀 3이고 실패는 없습니다. "소스 노트 등급"은 통과입니다. 블로그는 `docs/sources/`에 소스 노트가 없어 확인하지 못한 건수(`unchecked`)가 나오지 않았습니다. 그래서 `channel`이 없는 예전 노트가 확인하지 못한 건수로만 나오는지는 블로그에서 확인되지 않았습니다.
- 블로그의 커밋 훅이 prettier를 돌리지만 설치한 파일은 바뀌지 않았고, 커밋 뒤의 `--dry-run`에서 바뀔 것이 없었습니다.
- 먼저 실행한 `--dry-run`은 실행 파일과 프로젝트를 바꾸지 않았고, 바뀔 것으로 낸 목록이 실제로 바뀐 것과 같았습니다. 한 번 더 실행하면 바뀌는 것이 없습니다.

블로그에서 실행한 `lore update`의 출력입니다. 경로만 `~`와 `<블로그>`로 줄였습니다.

```json
{"ok":true,"dry_run":false,"from":"0.8.0","to":"0.9.0","executables":[{"path":"~/.local/bin/lore","change":"updated"}],"not_installed":["lore-connector-git","lore-connector-github","lore-extractor-image","lore-extractor-markdown","lore-extractor-xlsx"],"project":{"root":"<블로그>","files":[{"path":"lore.config.yaml","change":"unchanged"},{"path":"docs/specs/","change":"unchanged"},{"path":"docs/decisions/","change":"unchanged"},{"path":"docs/incidents/","change":"unchanged"},{"path":"docs/sources/","change":"unchanged"},{"path":"AGENTS.md","change":"updated"},{"path":"CLAUDE.md","change":"unchanged"},{"path":".claude/skills/lore-record/SKILL.md","change":"unchanged"},{"path":".claude/skills/lore-source/SKILL.md","change":"updated"},{"path":".claude/skills/lore-sync/SKILL.md","change":"unchanged"},{"path":".github/workflows/lore.yml","change":"updated"}]}}
```
