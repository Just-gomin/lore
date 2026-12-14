import { loadCart } from "../cart/store";
import { Coupon, priceOf } from "../pricing/discount";
import { orderIdFor } from "./idempotency";

export type Order = {
  id: string;
  // 주문할 때의 가격을 그대로 복사해 둔다. 나중에 상품 가격이 바뀌어도 주문 금액은 그대로다.
  lines: { sku: string; quantity: number; price: number }[];
  total: number;
};

export async function placeOrder(cartId: string, requestKey: string, coupon?: Coupon): Promise<Order> {
  const cart = await loadCart(cartId);
  const lines = cart.map((line) => ({
    sku: line.product.sku,
    quantity: line.quantity,
    price: priceOf(line.product, line.quantity, coupon),
  }));
  const total = lines.reduce((sum, line) => sum + line.price, 0);
  const id = orderIdFor(requestKey, () => `ORD-${Date.now()}`);
  return { id, lines, total };
}
