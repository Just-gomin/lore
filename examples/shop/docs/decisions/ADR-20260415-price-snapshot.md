---
id: ADR-20260415-price-snapshot
title: 주문할 때의 가격을 주문에 복사해 둔다
status: accepted
specs: [pricing, checkout]
sources: [SRC-20260412-pricing-meeting]
confidence: stated
---

## 배경

상품 가격을 바꾸면 이미 받은 주문의 금액까지 바뀌어 보였습니다.

## 결정

`src/checkout/place-order.ts`의 `placeOrder`가 주문 줄마다 그때의 가격을 복사해 둡니다. 주문 금액은 상품 목록을 다시 읽지 않습니다.

## 검토한 대안

- 가격 이력 표를 두고 주문 시각으로 찾기. 조회가 복잡해져 고르지 않았습니다.

## 결과와 감수한 비용

- 주문 줄마다 가격이 중복 저장됩니다.
