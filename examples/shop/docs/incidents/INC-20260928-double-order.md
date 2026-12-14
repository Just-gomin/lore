---
id: INC-20260928-double-order
title: 결제 버튼을 두 번 눌러 주문이 두 개 생김
specs: [checkout]
decisions: [ADR-20261002-order-idempotency]
sources: [SRC-20260929-double-order-thread]
---

## 무슨 일이 있었나

응답이 늦어 결제 버튼을 다시 누른 고객의 주문이 두 개 만들어졌습니다.

## 원인

주문 요청을 구분할 키가 없었습니다.

## 조치

요청 키로 중복 주문을 막았습니다.
