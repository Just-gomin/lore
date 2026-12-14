# INDEX

모든 기록의 한 줄 목록입니다. `lore build`가 만드는 파일이니 손으로 고치지 마세요. ID 순으로 정렬하고 스펙별로 묶습니다.

## cart

- `cart` · 장바구니 · [스펙](specs/cart.md)
- `ADR-20260310-cart-in-session` · 장바구니를 세션에 저장한다 · [결정](decisions/ADR-20260310-cart-in-session.md) · [대체됨: ADR-20260725-cart-in-db]
- `ADR-20260725-cart-in-db` · 장바구니를 디비에 저장한다 · [결정](decisions/ADR-20260725-cart-in-db.md)
- `INC-20260720-cart-lost` · 배포 뒤 장바구니가 비워짐 · [사고](incidents/INC-20260720-cart-lost.md)
- `SRC-20260721-cart-lost-thread` · 장바구니 유실 대응 스레드 · [소스 노트](sources/SRC-20260721-cart-lost-thread.md)

## catalog

- `catalog` · 상품 목록 · [스펙](specs/catalog.md)

## checkout

- `checkout` · 주문 · [스펙](specs/checkout.md)
- `ADR-20260415-price-snapshot` · 주문할 때의 가격을 주문에 복사해 둔다 · [결정](decisions/ADR-20260415-price-snapshot.md)
- `ADR-20261002-order-idempotency` · 주문 요청에 요청 키를 받아 중복 주문을 막는다 · [결정](decisions/ADR-20261002-order-idempotency.md)
- `INC-20260928-double-order` · 결제 버튼을 두 번 눌러 주문이 두 개 생김 · [사고](incidents/INC-20260928-double-order.md)
- `SRC-20260412-pricing-meeting` · 주문 금액 표시 회의 · [소스 노트](sources/SRC-20260412-pricing-meeting.md)
- `SRC-20260929-double-order-thread` · 중복 주문 대응 스레드 · [소스 노트](sources/SRC-20260929-double-order-thread.md)

## notification

- `notification` · 주문 알림 · [스펙](specs/notification.md)

## pricing

- `pricing` · 가격과 할인 · [스펙](specs/pricing.md)
- `ADR-20260415-price-snapshot` · 주문할 때의 가격을 주문에 복사해 둔다 · [결정](decisions/ADR-20260415-price-snapshot.md)
- `ADR-20261120-coupon-stacking` · 쿠폰 두 장을 함께 쓰게 한다 · [결정](decisions/ADR-20261120-coupon-stacking.md)
- `SRC-20260412-pricing-meeting` · 주문 금액 표시 회의 · [소스 노트](sources/SRC-20260412-pricing-meeting.md)
- `SRC-20261118-coupon-request` · 쿠폰 중복 사용 요청 · [소스 노트](sources/SRC-20261118-coupon-request.md)

## shipping

- `shipping` · 배송비 · [스펙](specs/shipping.md)

## shop

- `shop` · 쇼핑몰 · [스펙](specs/shop.md)
