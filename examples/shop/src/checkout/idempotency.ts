// 같은 주문 요청이 두 번 와도 주문은 하나만 만든다.
const seen = new Map<string, string>();

export function orderIdFor(requestKey: string, create: () => string): string {
  const existing = seen.get(requestKey);
  if (existing) return existing;
  const id = create();
  seen.set(requestKey, id);
  return id;
}
