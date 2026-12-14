import { placeOrder } from "./place-order";

test("같은 요청 키로 두 번 주문하면 주문은 하나다", async () => {
  const first = await placeOrder("c1", "req-1");
  const second = await placeOrder("c1", "req-1");
  expect(second.id).toBe(first.id);
});
