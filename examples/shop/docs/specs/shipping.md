---
id: shipping
title: 배송비
paths:
  - src/shipping/**
tests: []
depends_on: []
---

## 지금 동작

할인 뒤 금액이 3만 원 이상이면 배송비가 없고, 아니면 3천 원입니다.

스펙에는 의존을 적지 않았지만 코드는 `src/lib/free-shipping.ts`를 거쳐 가격 기능을 씁니다. 정적 분석이 이 의존을 추론합니다.
