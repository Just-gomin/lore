import { Order } from "../checkout/place-order";

export function orderMail(order: Order): string {
  return `주문 ${order.id}이 접수되었습니다. 결제 금액 ${order.total}원`;
}
