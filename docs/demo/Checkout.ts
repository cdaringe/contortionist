import * as Cart from './Cart.ts';
export function total(x: number): number {
  return (Cart.subtotal(x) + 5);
}
