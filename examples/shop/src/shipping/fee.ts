import { Product } from "../catalog/products";
import { qualifiesForFreeShipping } from "../lib/free-shipping";

export function shippingFee(product: Product, quantity: number): number {
  return qualifiesForFreeShipping(product, quantity) ? 0 : 3000;
}
