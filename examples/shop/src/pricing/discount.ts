import { Product } from "../catalog/products";
import { roundWon } from "../lib/money";

export type Coupon = { code: string; rate: number };

// 쿠폰은 한 주문에 하나만 적용한다.
export function priceOf(product: Product, quantity: number, coupon?: Coupon): number {
  const base = product.price * quantity;
  return coupon ? roundWon(base * (1 - coupon.rate)) : base;
}
