import * as Pricing from './Pricing.ts';
export function total(x: number): number {
  return (Pricing.cost(x) + 5);
}
