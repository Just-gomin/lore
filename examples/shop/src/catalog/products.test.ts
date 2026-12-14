import { findProduct } from "./products";

test("SKU로 상품을 찾는다", () => {
  expect(findProduct("TEA-01")?.name).toBe("녹차");
});
