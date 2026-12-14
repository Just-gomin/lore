---
id: INC-20260720-cart-lost
title: 배포 뒤 장바구니가 비워짐
specs: [cart]
decisions: [ADR-20260725-cart-in-db]
sources: [SRC-20260721-cart-lost-thread]
---

## 무슨 일이 있었나

배포 직후 로그인한 고객들의 장바구니가 모두 비었습니다.

## 원인

장바구니를 세션에 저장했는데, 배포 때 세션 저장소가 새로 시작되었습니다.

## 조치

장바구니를 디비로 옮겼습니다.
