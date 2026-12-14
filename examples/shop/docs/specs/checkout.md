---
id: checkout
title: 주문
paths:
  - src/checkout/**
tests:
  - src/checkout/**/*.test.ts
depends_on: [cart, pricing]
parent: shop
---

## 지금 동작

장바구니를 읽어 주문을 만듭니다. 주문할 때의 가격을 주문에 복사해 두고, 같은 요청 키로 온 주문은 하나로 합칩니다.
