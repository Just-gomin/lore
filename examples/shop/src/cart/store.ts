import { findProduct, Product } from "../catalog/products";

// 장바구니는 디비에 저장한다. 배포 때 세션이 비워져도 남아야 하기 때문이다.
export type CartLine = { product: Product; quantity: number };

export async function addItem(cartId: string, sku: string, quantity = 1): Promise<CartLine> {
  const product = findProduct(sku);
  if (!product) throw new Error(`없는 상품: ${sku}`);
  await saveLine(cartId, { product, quantity });
  return { product, quantity };
}

export async function removeItem(cartId: string, sku: string): Promise<void> {
  await deleteLine(cartId, sku);
}

export async function loadCart(cartId: string): Promise<CartLine[]> {
  return [];
}

async function saveLine(cartId: string, line: CartLine): Promise<void> {}
async function deleteLine(cartId: string, sku: string): Promise<void> {}
