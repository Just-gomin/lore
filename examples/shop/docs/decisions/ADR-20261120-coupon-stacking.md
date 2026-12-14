---
id: ADR-20261120-coupon-stacking
title: 쿠폰 두 장을 함께 쓰게 한다
status: proposed
specs: [pricing]
sources: [SRC-20261118-coupon-request]
confidence: stated
---

## 배경

고객사가 가입 쿠폰과 행사 쿠폰을 함께 쓰게 해 달라고 요청했습니다.

## 결정

`src/pricing/discount.ts`의 `priceOf`가 쿠폰 목록을 받아 순서대로 적용합니다. 아직 검토 중입니다.

## 검토한 대안

## 결과와 감수한 비용

- 할인 순서에 따라 금액이 달라집니다.
