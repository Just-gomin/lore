---
name: lore-init-channels
description: 기존 코드와 이력이 있는 프로젝트에 lore를 들일 때 1단계로, 팀이 결정에 쓰는 도구를 리드 개발자에게 묻고 포함할 채널, 민감도 등급, 수집 경로를 lore.config.yaml에 적는다. lore init이 next로 channels를 낼 때 쓴다.
---

# lore 도입 1단계: 채널 고르기

결정이 오간 곳을 채널로 등록합니다. 고르지 않은 곳은 읽지 않습니다. 질문에는 프로젝트의 리드 개발자가 답합니다.

## 1. 지금 상태 보기

```sh
lore init
```

`next`가 `channels`가 아니면 이 단계는 끝났습니다. `next`에 맞는 스킬로 넘어갑니다.

`lore.config.yaml`에 `check.scope`가 없으면, 이미 `lore install`을 실행했던 레포라 판단이 드는 검사가 모든 파일을 보고 있습니다. 사람에게 알리고, 동의하면 `check:` 아래에 `scope: []`를 더해 `lore init`을 마친 모듈부터 검사를 켭니다.

## 2. 도구 묻기

리드 개발자에게 아래를 묻습니다. 답을 짐작해 채우지 않습니다.

- 결정을 어디서 이야기했나요? 예: GitHub PR과 이슈, Slack, 카카오톡, 회의, Google Drive 문서, 위키
- 채널마다 어디까지 포함할까요? 대화방, 폴더, 기간
- 채널마다 민감한 내용이 섞이나요? 개인 대화, 계약, 인사, 정산
- 원본을 어디에 둘까요? 두 가지를 묻습니다.
  - 원본을 텍스트로 바꾼 원문(마크다운, 텍스트)을 기기의 로컬 폴더에 모아 둘까요? 둔다면 어느 채널의 것을 둘까요? 원문은 정제하기 전 내용이 그대로 들어가므로 레포에는 두지 않습니다. 레포 밖 폴더(예: `~/lore-origins/<프로젝트>`)에 두고, 레포에는 정제한 소스 노트만 둡니다. 이 폴더는 기기마다 따로 있어서 다른 기기와 CI에는 없습니다.
  - 사진, 엑셀, 녹음, 영상, PDF 같은 원래 파일은 레포에 두지 않습니다. 원래 있던 곳에 링크가 없는 파일을 올릴 외부 폴더(Drive 등)는 어디인가요?

## 3. 채널마다 정할 것

- `id`: 영문 소문자로 짧게 짓습니다. `lore add source` 입력의 `channel`과 같아야 합니다.
- `sensitivity`
  - `normal`: 정제한 내용과 원본 링크를 남깁니다.
  - `sensitive`: 원본 링크와 한 줄 제목만 남깁니다. 개인 대화가 섞이거나 계약을 다루는 곳입니다.
  - `excluded`: 읽지 않습니다. 인사, 정산 관련 채널입니다.
- `tool`: 수집 경로입니다.
  - 커넥터 실행 파일 이름: git 이력은 `lore-connector-git`, GitHub PR과 이슈는 `lore-connector-github`
  - `agent`: 에이전트에 연결된 도구(MCP 등)로 읽는 곳. 예: Slack, Google Drive, 위키
  - `file`: 사람이 내보낸 파일로 가져오는 곳. 예: 카카오톡 대화 내보내기, 회의 녹음 전사
- `scope`: 포함할 대화방, 폴더, 기간을 사람이 읽는 글로 적습니다. 코어는 읽지 않고 2단계 스킬이 읽습니다.
- `originals: local`: 이 채널의 원문을 레포 밖 원문 폴더(`origins.dir`)에 둡니다. `normal` 채널에만 적습니다. `sensitive`, `excluded` 채널에 적으면 쓰이지 않고 `lore init`이 `ignored`로 보여 줍니다. 그런 채널과 이 항목이 없는 채널의 원문은 두지 않습니다. git 이력과 GitHub 커넥터 채널은 원본이 이미 레포와 GitHub에 있고 커넥터가 최신 판을 확인하므로 보통 적지 않습니다. 예전 값 `originals: repo`는 설정 오류입니다.

같은 도구라도 수집 경로가 다르면 채널을 나눕니다. 예: GitHub에서 커넥터로 병합된 PR을 모으는 채널과, 에이전트 도구로 열린 이슈의 논의를 읽는 채널

## 4. 설정에 적기

`lore.config.yaml`의 `channels`에 적고, 원본을 둘 곳은 `origins`에 적습니다.

```yaml
origins:
  dir: ~/lore-origins/shop
  fallback: https://drive.google.com/drive/folders/...

channels:
  - id: github
    tool: lore-connector-github
    sensitivity: normal
    scope: 2025년 이후 병합된 PR
  - id: meeting
    tool: file
    sensitivity: normal
    originals: local
    scope: 주간 회의 자료
  - id: kakaotalk
    tool: file
    sensitivity: sensitive
    scope: 고객사 공지방. 개인 대화방은 넣지 않음
```

- `origins.dir`: 원문을 둘 레포 밖 로컬 폴더입니다. `~`나 절대 경로로 적고, `~`는 기기마다 그 기기의 홈 폴더로 풀립니다. 프로젝트 홈 안을 가리키면 설정 오류입니다. 원문을 두지 않기로 했으면 적지 않습니다. 그러면 원본은 링크로만 가리킵니다.
- `origins.fallback`: 원래 파일을 올릴 외부 폴더의 위치입니다. 코어는 보여 주기만 하고 `lore-source` 스킬이 읽습니다.
- `origins.max_bytes`: 원문 하나의 크기 상한입니다. 적지 않으면 1MB(1048576)입니다.

## 5. 확인

```sh
lore init
```

`channels`에 적은 채널이 모두 나오고, `origins`에 적은 경로(`local`은 이 기기에서 풀린 경로, `exists`는 그 폴더가 이 기기에 있는지)와 원문을 두기로 한 채널의 `originals`가 `local`로 나오고, `next`가 `collect`이면 `lore-init-collect` 스킬로 넘어갑니다. 설정 변경은 PR로 올려 리드 개발자가 확인합니다.
