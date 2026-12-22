import { run as checkout } from './Checkout.js';
import { run as shortcut } from './shortcut.js';

export function setup(render, capture) {
  const run = document.querySelector('#run');
  const bypass = document.querySelector('#bypass');
  const status = document.querySelector('#status');
  const mode = document.querySelector('#mode');
  const reducedMotion = matchMedia('(prefers-reduced-motion: reduce)');
  const count = 3;

  function update() {
    document.querySelector('#verdict').textContent = bypass.checked
      ? 'Bypasses the subtotal' : 'Uses the subtotal';
    document.querySelector('#explanation').textContent = bypass.checked
      ? 'Checkout asks Pricing directly. Any discount applied by Basket would be skipped.'
      : 'Checkout asks Basket for the subtotal, then adds $5 for shipping.';
    document.querySelector('.demo').classList.toggle('bypassed', bypass.checked);
    status.textContent = bypass.checked
      ? 'Forbidden call: Checkout → Pricing'
      : 'Checkout → Basket → Pricing';
    render(bypass.checked, mode.value);
  }

  // Replay the browser's call trace on the selected build-time LikeC4 view.
  async function step(name, message) {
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
