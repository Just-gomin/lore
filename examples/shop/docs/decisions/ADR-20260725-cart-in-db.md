---
id: ADR-20260725-cart-in-db
title: 장바구니를 디비에 저장한다
status: accepted
supersedes: ADR-20260310-cart-in-session
specs: [cart]
sources: [SRC-20260721-cart-lost-thread, https://github.com/example/shop/pull/42]
confidence: stated
---

## 배경

배포 때 세션이 비워지면서 고객의 장바구니가 사라졌습니다.

## 결정

장바구니를 디비에 저장하고 장바구니 ID로 읽습니다. 세션에는 장바구니 ID만 둡니다.

## 검토한 대안

- 세션 저장소를 영속 저장소로 바꾸기. 세션 만료 정책과 엮여 고르지 않았습니다.

## 결과와 감수한 비용

- 버려진 장바구니를 지우는 작업이 따로 필요합니다.
