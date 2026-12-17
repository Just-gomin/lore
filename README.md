# lore

결정 기록을 코드 옆에 두고 조회하는 AI Native SDLC 도구입니다. 코드를 왜 이렇게 만들었는지를 레포의 `docs/`에 마크다운으로 남기고, `lore`가 그것을 디비로 컴파일해 에이전트와 사람이 조회합니다.

## 설치

### 릴리스에서 받기

macOS(Apple Silicon)와 Linux(x86_64)용 실행 파일이 [릴리스](https://github.com/Just-gomin/lore/releases)에 있습니다. 최신 릴리스를 받아 `~/.local/bin`에 둡니다.

macOS(Apple Silicon):

```sh
mkdir -p ~/.local/bin
curl -fsSL https://github.com/Just-gomin/lore/releases/latest/download/lore-aarch64-apple-darwin.tar.gz | tar -xzf - -C ~/.local/bin
```

Linux(x86_64):

```sh
mkdir -p ~/.local/bin
curl -fsSL https://github.com/Just-gomin/lore/releases/latest/download/lore-x86_64-unknown-linux-gnu.tar.gz | tar -xzf - -C ~/.local/bin
```

버전이 나오면 설치된 것입니다.

```sh
lore --version
```

`lore`를 찾지 못하면 `~/.zshrc`나 `~/.bashrc`에 `export PATH="$HOME/.local/bin:$PATH"`를 더하고 터미널을 새로 엽니다.

다른 폴더에 두어도 됩니다. `lore update`는 실행한 `lore`가 있는 자리의 파일을 바꾸므로, `sudo` 없이 쓸 수 있는 폴더여야 합니다.

### 소스에서 빌드

Rust가 있으면 `main`의 소스로 빌드해 설치할 수 있습니다. 실행 파일은 `~/.cargo/bin`에 놓입니다.

```sh
cargo install --locked --git https://github.com/Just-gomin/lore lore
```

### 설치한 뒤

lore를 쓸 프로젝트(git 레포)에서 `lore install`을 실행합니다. 설정 파일과 문서 뼈대, 에이전트 안내문, 스킬, CI 워크플로가 생깁니다.

```sh
lore install
```

그 뒤 버전을 올릴 때는 다시 받지 않고 [`lore update`](#버전-올리기)를 씁니다.

## 명령

| 명령             | 역할                                                           |
| ---------------- | -------------------------------------------------------------- |
| `lore install`   | 설정 파일, 문서 뼈대, 에이전트 안내문, 스킬, CI 워크플로 설치  |
| `lore uninstall` | 설치한 안내문 구간, 스킬, CI 워크플로 제거                     |
| `lore update`    | 로컬 실행 파일과 프로젝트를 릴리스 버전에 맞춤                 |
| `lore init`      | 기존 이력 확보와 첫 디비 구축                                  |
| `lore add`       | 결정, 사고, 소스 노트 추가                                     |
| `lore why`       | 코드나 기능의 배경 조회                                        |
| `lore impact`    | 변경의 영향 범위 파악                                          |
| `lore build`     | 소스를 읽어 디비로 컴파일                                      |
| `lore check`     | 신선도 검사                                                    |
| `lore sync`      | 코드 변경분에 맞춰 소스 갱신                                   |

모든 명령은 JSON을 출력합니다. 사람이 읽을 때는 `--for-human`을 붙입니다.

`lore why`와 `lore impact`는 `--html <파일>`을 붙이면 결과를 브라우저에서 보는 HTML 한 장으로도 씁니다. impact는 영향 그래프, why는 결정과 사고의 타임라인입니다.

```sh
lore impact services/payment/core/charge.ts --hop=2 --html impact.html
lore why payment-retry --html why.html
```

### 버전 올리기

새 릴리스가 나오면 lore를 쓰는 프로젝트에서 `lore update`를 실행합니다. 설치된 실행 파일을 바꾸고, 새 lore로 `lore install`을 다시 실행해 워크플로의 버전까지 맞춥니다. 공개된 릴리스를 `curl`로 받으므로 GitHub 로그인은 필요 없습니다.

```sh
lore update --dry-run --for-human   # 바뀔 것만 봅니다
lore update
```

## 예제로 시험해 보기

[`examples/shop`](examples/shop/README.md)은 기능, 결정, 사고, 소스 노트가 서로 이어진 작은 쇼핑몰 예제입니다. clone한 뒤 바로 주요 명령을 돌려 볼 수 있습니다.

```sh
cargo build
cd examples/shop
../../target/debug/lore impact catalog --hop=3 --html impact.html
../../target/debug/lore why cart --html why.html
```

## 개발

Rust로 만듭니다. `Cargo.toml`은 Rust의 패키지 명세 파일로, Node.js의 `package.json`에 해당합니다. lore를 쓰는 프로젝트의 설정 파일인 `lore.config.yaml`과는 다른 파일입니다.

```sh
cargo build          # 빌드
cargo test           # 테스트
cargo fmt --all      # 포맷
cargo clippy --all-targets -- -D warnings   # 린트
cargo run -- help --for-human               # 실행
```
