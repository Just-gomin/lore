# 쇼핑몰 예제

lore 명령을 바로 시험해 볼 수 있는 작은 샘플 프로젝트입니다. 가짜 쇼핑몰의 TypeScript 코드 몇 개와, 그 코드에 얽힌 기능 스펙, 결정, 사고, 소스 노트가 서로 이어져 있습니다. 코드는 실행하지 않고 lore가 읽기만 합니다.

## 시험해 보기

레포 최상위에서 lore를 빌드하고 이 폴더로 옵니다. 디비는 첫 조회 때 저절로 만들어지므로 `lore build`를 따로 돌리지 않아도 됩니다.

```sh
cargo build
cd examples/shop
alias lore=../../target/debug/lore
```

```sh
lore impact catalog --hop=3 --for-human               # 상품 목록을 바꾸면 3홉까지 어디가 흔들리나
lore impact src/pricing/discount.ts --for-human       # 파일 하나에서 출발. 배송비는 추론 의존으로만 닿음
lore why cart --for-human                             # 세션 저장 → 사고 → 디비 저장으로 바뀐 결정
lore why src/checkout/place-order.ts --for-human      # 파일로 묻기. 본문에 이 파일을 적은 결정이 위로
lore why 'src/pricing/discount.ts#priceOf' --for-human  # 심볼로 묻기
lore why INC-20260928-double-order --for-human        # 사고가 낳은 결정
lore check --for-human                                # 신선도 검사. 모두 통과하거나 건너뜀
lore check --report --for-human                       # 근거 없는 결정 비율

lore impact catalog --hop=3 --html impact.html        # 영향 그래프
lore why cart --html why.html                         # 결정과 사고의 타임라인
open impact.html                                      # Linux는 xdg-open
```

`--for-human`을 빼면 JSON이 나옵니다. 조회하면 `.lore/`에 디비가 생기는데, 그 폴더는 git이 무시합니다. HTML 파일은 이 폴더에 생기니 다 본 뒤 지우면 됩니다.

## 구성

| 기능 (`docs/specs/`) | 코드              | 선언한 의존        | 코드가 실제로 쓰는 것                 |
| -------------------- | ----------------- | ------------------ | ------------------------------------- |
| `shop` 쇼핑몰        | `src/index.ts`    | 없음               | cart, checkout                        |
| `catalog` 상품 목록  | `src/catalog/`    | 없음               | 없음                                  |
| `cart` 장바구니      | `src/cart/`       | catalog            | catalog                               |
| `pricing` 가격과 할인 | `src/pricing/`   | catalog            | catalog, `src/lib/money.ts`           |
| `checkout` 주문      | `src/checkout/`   | cart, pricing      | cart, pricing                         |
| `notification` 주문 알림 | `src/notification/` | checkout     | checkout                              |
| `shipping` 배송비    | `src/shipping/`   | 없음               | catalog, `src/lib/free-shipping.ts`를 거쳐 pricing |

- **홉**: `catalog`에서 출발하면 cart와 pricing이 1홉, checkout이 2홉, notification이 3홉입니다.
- **추론 의존**: `shipping`은 스펙에 의존을 적지 않았지만, 어느 기능에도 속하지 않은 `src/lib/free-shipping.ts`를 거쳐 가격 코드를 씁니다. `lore.config.yaml`에서 `analysis`를 켰으므로 정적 분석이 이 길을 찾아 `inferred`로 표시합니다.
- **기록**:

| 기록 | 기능 | 보여 주는 것 |
| ---- | ---- | ------------ |
| `ADR-20260310-cart-in-session` | cart | 근거 없이 추론한 결정(`confidence: inferred`). 뒤 결정에 대체됨 |
| `INC-20260720-cart-lost` | cart | 장바구니 유실 사고. 아래 결정을 낳음 |
| `ADR-20260725-cart-in-db` | cart | `supersedes`로 앞 결정을 대체. 소스 노트와 PR 주소를 근거로 둠 |
| `ADR-20260415-price-snapshot` | pricing, checkout | 두 기능에 걸친 결정. 본문이 파일과 심볼을 언급 |
| `INC-20260928-double-order` | checkout | 중복 주문 사고. 아래 결정을 낳음 |
| `ADR-20261002-order-idempotency` | checkout | 사고에서 나온 결정 |
| `ADR-20261120-coupon-stacking` | pricing | 제안 상태의 결정. 근거가 민감 채널의 소스 노트 |
| `docs/sources/` | | 회의, 대응 스레드, 고객 요청. 민감 노트는 본문 없이 머리말만 둠 |

`AGENTS.md`는 `lore install`이 만든 안내문 구간입니다. `lore check`의 안내문 일치 검사를 통과하려고 둡니다.

## 바꿀 때

기록이나 코드를 고치면 이 폴더에서 `lore build`를 돌려 `docs/INDEX.md`를 함께 커밋합니다. `templates/agents.md`가 바뀌면 `lore install`로 `AGENTS.md`의 구간을 다시 씁니다(설치가 만드는 `.claude/`와 `.github/`는 지웁니다). `tests/example.rs`가 이 예제로 주요 명령을 돌려 깨지지 않았는지 확인합니다.
