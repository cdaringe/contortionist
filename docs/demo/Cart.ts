import * as Pricing from './Pricing.ts';
export function subtotal(x: number): number {
  return Pricing.cost(x);
}
