# 변경 기록

버전마다 바뀐 점과 올릴 때 주의할 점을 적습니다. 버전을 올리는 PR에서 함께 쓰고, 릴리스 워크플로가 태그 버전의 항목을 릴리스 노트로 씁니다. 0.9.0까지의 변경은 [GitHub 릴리스](https://github.com/Just-gomin/lore/releases)를 봅니다.

## 0.10.0

원문(정제하기 전 텍스트)을 레포에 두지 않습니다. 0.8.0, 0.9.0에서 레포 안 폴더에 두던 원문을 레포 밖 로컬 폴더로 옮기고, 레포에는 정제한 소스 노트만 둡니다([#78](https://github.com/Just-gomin/lore/pull/78)).

### 올릴 때 주의할 점

`originals`나 `origins.dir`을 설정에 적지 않은 프로젝트는 고칠 것이 없습니다. `lore update`만 실행하면 됩니다.

적은 프로젝트는 `lore.config.yaml`을 먼저 고친 뒤 `lore update`를 실행합니다. 아래 두 설정은 이제 오류이고, 고치지 않으면 `lore update`도 아무것도 바꾸지 않고 멈춥니다.

- 채널의 `originals: repo`: `originals: local`로 바꿉니다.
- 레포 안을 가리키거나 상대 경로로 적은 `origins.dir`: `~/lore-origins/<프로젝트>`처럼 `~`나 절대 경로로 적은 레포 밖 폴더로 바꿉니다.

레포에 이미 둔 원문은 `lore check`에서 실패합니다. 올린 뒤 다음과 같이 옮깁니다.

- 소스 노트가 가리키는 원문(`origin_in_repo`): 처음 등록할 때와 같은 입력으로 그 파일을 `lore add source --attach`에 다시 넘깁니다. 원문 폴더로 옮기고 레포의 파일을 지웁니다. 바뀐 소스 노트와 지워진 파일을 함께 커밋합니다.
- 소스 노트가 가리키지 않는 원문(`original_in_repo`): 필요 없는지 확인하고 `git rm`으로 지웁니다.
- 이미 푸시한 원문은 git 이력에 남습니다.

원문 폴더는 기기마다 따로 있습니다. 다른 기기와 CI에는 원문이 없으므로, 필요하면 직접 백업하거나 옮깁니다.

안내문과 스킬(`lore-source`, `lore-init-channels`, `lore-init-collect`)이 바뀌었습니다. `lore update`를 실행하면 워크플로와 함께 `AGENTS.md`의 lore 구간과 설치된 스킬도 바뀝니다.

### 바뀐 점

- **설정**: `origins.dir`은 `~`나 절대 경로로 적은 레포 밖 폴더만 받습니다. 채널의 `originals` 값은 `repo` 대신 `local`입니다.
- **`lore add source --attach`**: 원문을 `<origins.dir>/<소스 노트 ID>.<확장자>`로 복사하고, 소스 노트의 `origin`에는 기기마다 다른 경로 대신 `local:<소스 노트 ID>.<확장자>`를 적습니다. 출력의 `attached`는 이 기기의 절대 경로입니다.
- **`lore check`의 소스 노트 신선도**: `local:` 원문은 이 기기에 있을 때만 해시를 비교하고, 없으면 실패가 아니라 확인하지 못한 건수(`unchecked`)로 셉니다. 레포에 실린 원문은 `origin_in_repo`, `original_in_repo`로 실패합니다. `origin_outside_dir`은 없어졌습니다.
- **`lore check`의 소스 노트 등급**: `original_not_allowed`는 이제 원문을 두지 않게 된 채널의 노트가 `local:` 원문을 가리킬 때 나옵니다.
- **`lore check`의 매핑 누락**: 원문 폴더를 검사에서 빼던 예외가 없어졌습니다.
- **`lore init`**: 출력의 `origins`에 이 기기에서 `~`를 푼 경로(`local`)와 그 폴더가 있는지(`exists`)가 더해졌습니다. 채널의 `originals`는 `local`이나 `ignored`로 나옵니다.
- **`lore why`**: 소스 노트의 `local:` 원문이 이 기기에 있으면 그 경로를 `origin_path`로 냅니다. 사람용 출력에서는 "원문 파일" 줄입니다.
