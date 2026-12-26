import { total as checkout } from './Checkout.ts';
import { total as shortcut } from './shortcut.ts';

type Render = (direct: boolean, mode: string, active?: string) => void;
type Capture = (entry: typeof checkout, count: number) => {
  total: number; steps: { name: string; message: string }[];
};

export function setup(render: Render, capture: Capture) {
  const run = document.querySelector<HTMLButtonElement>('#run')!;
  const bypass = document.querySelector<HTMLInputElement>('#bypass')!;
  const status = document.querySelector<HTMLOutputElement>('#status')!;
  const mode = document.querySelector<HTMLSelectElement>('#mode')!;
  const reducedMotion = matchMedia('(prefers-reduced-motion: reduce)');
  const count = 3;

  function update() {
    document.querySelector('#verdict')!.textContent = bypass.checked
      ? 'Bypasses the subtotal' : 'Uses the subtotal';
    document.querySelector('#explanation')!.textContent = bypass.checked
      ? 'Checkout asks Pricing directly. Any discount applied by Cart would be skipped.'
      : 'Checkout asks Cart for the subtotal, then adds $5 for shipping.';
    document.querySelector('.demo')!.classList.toggle('bypassed', bypass.checked);
    status.textContent = bypass.checked
      ? 'Forbidden call: Checkout → Pricing'
      : 'Checkout → Cart → Pricing';
    render(bypass.checked, mode.value);
  }

  // Replay the browser's call trace on the selected build-time LikeC4 view.
  async function step(name: string, message: string) {
    render(bypass.checked, mode.value, name);
    status.textContent = message;
    await new Promise(resolve => setTimeout(resolve, 700));
  }

  run.addEventListener('click', async () => {
    if (run.getAttribute('aria-disabled') === 'true') return;
    const direct = bypass.checked;
    const { total, steps } = capture(direct ? shortcut : checkout, count);
    run.setAttribute('aria-disabled', 'true');
    bypass.disabled = mode.disabled = true;
    if (!reducedMotion.matches) {
      for (const { name, message } of steps) await step(name, message);
    }
    render(direct, mode.value);
    status.textContent = direct
      ? `$${total} total · Forbidden call: Checkout → Pricing.`
      : `$${total} total · Both calls match the diagram.`;
    run.removeAttribute('aria-disabled');
    bypass.disabled = mode.disabled = false;
  });

  bypass.addEventListener('change', () => {
    mode.value = 'diff';
    update();
  });
  mode.addEventListener('change', update);
  run.disabled = bypass.disabled = mode.disabled = false;
  update();
}
