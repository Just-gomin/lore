---
id: cart
title: 장바구니
paths:
  - src/cart/**
tests:
  - src/cart/**/*.test.ts
depends_on: [catalog]
parent: shop
---

## 지금 동작

담은 상품을 디비에 저장합니다. 없는 상품은 담지 않습니다.
