---
id: ADR-20260310-cart-in-session
title: 장바구니를 세션에 저장한다
status: accepted
specs: [cart]
sources: []
confidence: inferred
---

## 배경

이유 불명. 처음 만들 때 따로 저장소를 두지 않으려던 것으로 보입니다.

## 결정

장바구니를 로그인 세션에 저장합니다.

## 검토한 대안

## 결과와 감수한 비용

- 세션이 비워지면 장바구니도 사라집니다.
