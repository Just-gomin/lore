export type Product = {
  sku: string;
  name: string;
  price: number;
};

const PRODUCTS: Product[] = [
  { sku: "TEA-01", name: "녹차", price: 12000 },
  { sku: "CUP-01", name: "찻잔", price: 18000 },
];

export function findProduct(sku: string): Product | undefined {
  return PRODUCTS.find((product) => product.sku === sku);
}
