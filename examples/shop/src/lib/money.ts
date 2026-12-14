// 금액은 원 단위 정수로 다룬다. 어느 기능에도 속하지 않은 공용 도우미다.
export function roundWon(amount: number): number {
  return Math.round(amount);
}
