import { addItem } from "./store";

test("없는 상품은 담지 않는다", async () => {
  await expect(addItem("c1", "NONE")).rejects.toThrow();
});
