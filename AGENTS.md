# AGENTS.md

이 레포에서 일하는 에이전트가 가장 먼저 읽는 문서입니다. lore 자체를 만드는 레포입니다.

## 먼저 읽을 문서

- [`docs/plan/plan.md`](docs/plan/plan.md): 기획서. 무엇을 왜 만드는지와 확정한 결정 서른일곱 가지가 있습니다. 설계에 관한 질문은 여기서 먼저 찾습니다.
- [`docs/plan/stage-4.md`](docs/plan/stage-4.md): 지금 하고 있는 4단계의 작업 순서와 완료 기준입니다. 끝난 단계는 [`stage-2.md`](docs/plan/stage-2.md), [`stage-3.md`](docs/plan/stage-3.md)에 있습니다. 그 뒤 단계는 [`stage-5.md`](docs/plan/stage-5.md)(구현을 마치고 업무 프로젝트 적용을 기다림), [`stage-6.md`](docs/plan/stage-6.md)(구현을 마치고 업무 프로젝트 확인을 기다림), [`stage-7.md`](docs/plan/stage-7.md)(구현을 마치고 업무 프로젝트 확인을 기다림)이며, 앞 단계가 끝나기 전에 미리 썼습니다.
- [`docs/plan/visualize.md`](docs/plan/visualize.md): `lore why`와 `lore impact`의 `--html` 시각화 작업 지시서입니다. 구현, `v0.6.0` 릴리스, 블로그 재설치를 마쳤습니다.
- [`docs/plan/update.md`](docs/plan/update.md): 로컬 실행 파일과 프로젝트를 릴리스 버전에 맞추는 `lore update` 작업 지시서입니다. 구현과 `v0.7.0` 릴리스를 마쳤고, `v0.7.1`에서 Mac의 실행 파일과 블로그를 `lore update`로 맞추는 확인까지 마쳤습니다. `v0.9.0`까지의 릴리스와 확인 기록도 여기에 있고, 그 뒤 버전은 `CHANGELOG.md`에 적습니다.
- [`CHANGELOG.md`](CHANGELOG.md): `v0.10.0`부터 버전마다 바뀐 점과 올릴 때 주의할 점입니다. 버전을 올리는 PR에서 함께 쓰고, 그 항목이 릴리스 노트가 됩니다.

기획서와 다르게 만들어야 할 이유가 생기면 코드만 바꾸지 말고, 사람에게 묻고 기획서 9장의 결정 기록을 같은 PR에서 고칩니다.

## 지켜야 할 것

- lore 코어는 네트워크와 LLM 없이 동작합니다. 같은 입력에는 같은 출력을 냅니다. 릴리스를 내려받는 `lore update`만 예외이고, 다른 명령에 네트워크를 쓰지 않습니다. 요약이나 판단처럼 LLM이 필요한 일은 코어에 넣지 않고 에이전트 스킬에 둡니다.
- 모든 명령의 기본 출력은 JSON입니다. 사람용 텍스트는 `--for-human`일 때만 냅니다. JSON일 때는 오류도 표준 출력으로 냅니다.
- 디비는 소스에서 다시 만들 수 있는 빌드 산출물입니다. 커밋하지 않습니다.
- 원문(정제 전 텍스트)과 원래 파일은 레포에 두지 않고, 레포에는 정제한 소스 노트만 둡니다. 원문은 레포 밖 로컬 원문 폴더(`origins.dir`)에, 사진, 엑셀, 녹음, 영상, PDF 같은 원래 파일은 외부에 둡니다. 텍스트로 바꾸는 일은 스킬이 추출기를 불러서 하고, 코어는 `lore add source --attach`로 받은 파일을 원문 폴더에 복사만 합니다(기획서 2장 "원본과 소스 노트").
- 채널에서 자료를 꺼내는 커넥터와 파일을 읽는 추출기는 코어에 넣지 않습니다. 커넥터는 인자를 받아 표준 출력으로 JSON을 내는 별도 실행 파일(기획서 6장 커넥터 규약)이고 코어 크레이트에 의존하지 않습니다. 추출기는 표준 입력으로 JSON을 받아 표준 출력으로 후보를 내는 별도 실행 파일(기획서 6장 추출기 규약)이고, 역시 코어 크레이트에 의존하지 않습니다.

## 구조

| 경로                 | 내용                                                 |
| -------------------- | ---------------------------------------------------- |
| `src/main.rs`        | 진입점. 인자를 넘기고 결과를 출력만 합니다           |
| `src/lib.rs`         | `run`: 인자를 받아 출력과 종료 코드를 돌려줍니다     |
| `src/cli.rs`         | 명령 이름과 공통 옵션 해석                           |
| `src/output.rs`      | JSON과 사람용 텍스트 출력                            |
| `src/error.rs`       | 명령의 실패 이유와 소스 문제(`Problem`)              |
| `src/config.rs`      | `lore.config.yaml` 찾기와 읽기                       |
| `src/frontmatter.rs` | 머리말 분리와 항목 읽기                              |
| `src/source.rs`      | 소스 폴더를 훑어 종류별로 읽고 참조를 검사           |
| `src/git.rs`         | 추적 파일 목록, 현재 커밋, 작업 트리 상태            |
| `src/graph.rs`       | 소스와 파일로 노드와 엣지 계산                       |
| `src/analysis.rs`    | 정적 분석: JS·TS의 import로 파일 → 파일 의존         |
| `src/resolve.rs`     | 모듈 경로 해석: 상대 경로, tsconfig 별칭, pnpm 워크스페이스 |
| `src/symbols.rs`     | 심볼: 내보낸 이름과 그 이름을 쓰는 선언을 이음       |
| `src/db.rs`          | SQLite 스키마와 쓰기                                 |
| `src/index.rs`       | `docs/INDEX.md` 본문 만들기                          |
| `src/build.rs`       | `lore build`: 디비와 인덱스 만들기                   |
| `src/add.rs`         | `lore add`: 결정, 사고 기록, 스펙 만들기             |
| `src/add_source.rs`  | `lore add source`: 등급을 적용해 소스 노트 만들기. `--attach`로 받은 텍스트 원문을 레포 밖 원문 폴더에 두고(`origin: local:<ID>.md`), 외부 링크로 되돌릴 때는 그 원문을 지움. 레포에 실린 옛 원문은 원문 폴더로 옮김 |
| `src/install.rs`     | `lore install`, `lore uninstall`: 안내문, 뼈대, 스킬, 워크플로 |
| `src/update.rs`      | `lore update`: 실행 파일과 프로젝트를 릴리스 버전에 맞춤. 네트워크(`curl`)를 쓰는 유일한 곳 |
| `src/check.rs`       | `lore check`: 기계적 검사와 판단이 드는 검사         |
| `src/query.rs`       | 조회 준비: 디비를 최신으로 맞추고 대상 해석          |
| `src/why.rs`         | `lore why`: ID, 파일 경로, 심볼로 결정과 사고 조회   |
| `src/impact.rs`      | `lore impact`: 영향 범위의 다섯 묶음                 |
| `src/visual.rs`      | `--html`: 조회 결과와 문서 본문을 HTML 한 장으로 씀  |
| `src/visual.html`    | 시각화 페이지 틀: impact 그래프, why 타임라인        |
| `src/report.rs`      | `lore check --report`: 근거 없는 결정과 스펙 크기 보고 |
| `src/sync.rs`        | `lore sync`: 이름 변경에 맞춰 스펙의 경로 고치기     |
| `src/init.rs`        | `lore init`: 기존 프로젝트 도입의 진행 상태          |
| `connectors/common/` | 커넥터와 추출기가 함께 쓰는 출력 형식, 소스 노트 읽기, GitHub 주소 해석, 추출기 입력 |
| `connectors/git/`    | `lore-connector-git`: git 이력에서 소스 노트 후보 뽑기 |
| `connectors/github/` | `lore-connector-github`: GitHub PR과 이슈에서 후보 뽑기, 최신 판 목록 |
| `extractors/image/`  | `lore-extractor-image`: 이미지의 글자를 tesseract로 읽어 후보로 |
| `extractors/markdown/` | `lore-extractor-markdown`: 마크다운과 텍스트 파일을 후보로 |
| `extractors/xlsx/`   | `lore-extractor-xlsx`: 엑셀과 ods의 보이는 시트를 마크다운 표로 |
| `templates/`         | 바이너리에 넣는 템플릿, 안내문, 기본 설정, 스킬(`lore init` 스킬 포함), 워크플로 |
| `.github/workflows/` | 이 레포의 CI(`ci.yaml`)와 태그를 올리면 바이너리를 올리는 릴리스(`release.yaml`) |
| `.github/scripts/changelog-entry.sh` | `CHANGELOG.md`에서 한 버전의 항목을 뽑음. `release.yaml`이 릴리스 노트로 씀 |
| `tests/cli.rs`       | 바이너리를 실행해 출력 계약을 확인하는 테스트        |
| `tests/sources.rs`   | 고정 예제로 소스 읽기를 확인하는 테스트              |
| `tests/build.rs`     | 고정 예제로 `lore build`를 확인하는 테스트           |
| `tests/analysis.rs`  | 분석용 고정 예제로 정적 분석을 확인하는 테스트       |
| `tests/index.rs`     | 고정 예제로 `docs/INDEX.md` 생성을 확인하는 테스트   |
| `tests/why.rs`       | 고정 예제로 `lore why` 조회를 확인하는 테스트        |
| `tests/add.rs`       | 고정 예제로 `lore add`(결정, 사고, 스펙)를 확인하는 테스트 |
| `tests/add_source.rs` | 고정 예제로 `lore add source`를 확인하는 테스트     |
| `tests/install.rs`   | 빈 레포와 기존 파일로 `lore install`을 확인하는 테스트 |
| `tests/uninstall.rs` | 설치한 것만 걷어내는지 확인하는 테스트               |
| `tests/update.rs`    | 가짜 `curl`로 `lore update`를 확인하는 테스트        |
| `tests/skills.rs`    | 스킬과 안내문의 명령 예시가 해석되는지 확인          |
| `tests/check.rs`     | 고정 예제로 `lore check`를 확인하는 테스트           |
| `tests/sync.rs`      | 고정 예제로 `lore sync`를 확인하는 테스트            |
| `tests/init.rs`      | 고정 예제로 `lore init`을 확인하는 테스트            |
| `tests/impact.rs`    | 고정 예제로 `lore impact`를 확인하는 테스트          |
| `tests/visual.rs`    | `--html`이 쓰는 파일과 출력을 확인하는 테스트        |
| `tests/extract.rs`   | 엑셀 추출기에서 결정의 근거 조회까지 잇는 통합 확인 |
| `tests/example.rs`   | `examples/shop`에서 검사, 조회, `--html`, README 명령이 도는지 확인 |
| `tests/common/`      | 고정 예제를 임시 git 레포로 만드는 도우미            |
| `tests/fixtures/`    | 고정 예제. `payment`는 정상, `invalid`는 잘못된 입력, `analysis`는 정적 분석용 |
| `examples/shop/`     | 사람이 명령을 시험해 보는 샘플 프로젝트. 기록이나 안내문이 바뀌면 [README](examples/shop/README.md)의 "바꿀 때"를 따릅니다 |

## 작업 방법

- 바꾸기 전후로 `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`를 돌립니다. 레포는 코어와 커넥터의 Cargo 워크스페이스라 `--workspace`가 없으면 코어만 검사합니다. CI가 같은 세 가지를 검사합니다.
- 출력 형식을 바꾸면 `tests/cli.rs`의 기대값도 같은 PR에서 바꿉니다.
- 테스트 이름은 무엇을 보장하는지 한국어 문장으로 씁니다.
- 릴리스는 `Cargo.toml`의 버전을 올린 PR을 병합한 뒤 `v<버전>` 태그를 올려 만듭니다. 그 버전 PR에서 `CHANGELOG.md`에 `## <버전>` 항목을 함께 씁니다. 바뀐 점과 올릴 때 주의할 점을 적고, 릴리스 뒤에 별도 PR로 기록하지 않습니다. 릴리스 워크플로가 이 항목을 릴리스 노트로 쓰고, 항목이 없거나 비어 있으면 릴리스를 만들지 않고 실패합니다. 태그를 올리기 전에 `.github/scripts/changelog-entry.sh <버전>`으로 노트를 미리 볼 수 있습니다. `lore install`이 설치한 워크플로는 자기 버전의 릴리스 바이너리를 받으므로, 릴리스가 없는 버전으로 설치한 워크플로는 실패합니다. 릴리스 뒤 `templates/`를 바꿨으면 다음 릴리스에서 버전을 올립니다. 같은 버전에 다른 안내문이 실리면, 설치한 레포에서 CI의 릴리스 바이너리가 안내문 일치를 실패시킵니다. 다른 레포에 설치할 때는 릴리스한 바이너리를 씁니다.
