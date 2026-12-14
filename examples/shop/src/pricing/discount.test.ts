import { priceOf } from "./discount";

test("쿠폰 할인율을 적용하고 원 단위로 반올림한다", () => {
  const tea = { sku: "TEA-01", name: "녹차", price: 12000 };
  expect(priceOf(tea, 1, { code: "WELCOME", rate: 0.1 })).toBe(10800);
});
