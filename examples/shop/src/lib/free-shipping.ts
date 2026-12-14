import { priceOf } from "../pricing/discount";
import { Product } from "../catalog/products";

// 무료 배송 기준은 할인 뒤 금액으로 본다.
export function qualifiesForFreeShipping(product: Product, quantity: number): boolean {
  return priceOf(product, quantity) >= 30000;
}
