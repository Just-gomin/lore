---
id: ADR-20261002-order-idempotency
title: 주문 요청에 요청 키를 받아 중복 주문을 막는다
status: accepted
specs: [checkout]
sources: [SRC-20260929-double-order-thread]
confidence: stated
---

## 배경

결제 버튼을 두 번 누르면 주문이 두 개 생겼습니다.

## 결정

`placeOrder`가 요청 키를 받고, `src/checkout/idempotency.ts`의 `orderIdFor`가 같은 키에 같은 주문 ID를 돌려줍니다.

## 검토한 대안

- 버튼을 누른 뒤 막기. 네트워크 재시도로 오는 중복은 막지 못해 고르지 않았습니다.

## 결과와 감수한 비용

- 요청 키를 기억하는 저장소가 필요합니다.
