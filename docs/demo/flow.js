import { run as checkout } from './Checkout.js';
import { run as shortcut } from './shortcut.js';
import { run as price } from './Pricing.js';

const scene = document.querySelector('#scene');
const run = document.querySelector('#run');
const bypass = document.querySelector('#bypass');
const status = document.querySelector('#status');
const wires = scene.querySelectorAll('.wire');
const nodes = scene.querySelectorAll('.node');
const reducedMotion = matchMedia('(prefers-reduced-motion: reduce)');
const count = 3;

function select(id) {
  for (const node of nodes) node.classList.toggle('active', node.id === id);
}

function update() {
  const target = bypass.checked ? 'Pricing' : 'Basket';
  document.querySelector('#binding').textContent = `run_${target}`;
  document.querySelector('#dependency').textContent = `'./${target}.js'`;
  scene.closest('.demo').classList.toggle('bypassed', bypass.checked);
  status.textContent = bypass.checked
    ? 'Forbidden call: Checkout → Pricing'
    : 'Checkout → Basket → Pricing';
}

// Replay this example's known call sequence, not an in-browser Rust verifier.
async function step(id, message, wire, direction) {
  select(id);
  status.textContent = message;
  wire?.classList.add(direction);
  await new Promise(resolve => setTimeout(resolve, 570));
  wire?.classList.remove(direction);
}

run.addEventListener('click', async () => {
  const direct = bypass.checked;
  const total = (direct ? shortcut : checkout)(count);
  if (run.getAttribute('aria-disabled') === 'true') return;
  run.setAttribute('aria-disabled', 'true');
  bypass.disabled = true;
  if (!reducedMotion.matches) {
    await step('checkout', 'Checkout receives 3 items.', direct ? null : wires[0], 'out');
    if (!direct) await step('basket', 'Basket asks Pricing for a subtotal.', wires[1], 'out');
    await step('pricing', `Pricing returns $${price(count)}.`, direct ? null : wires[1], 'back');
    if (!direct) await step('basket', 'Basket returns the subtotal.', wires[0], 'back');
    await step('checkout', 'Checkout adds $5 shipping.');
  }
  select(null);
  status.textContent = direct
    ? `$${total} total · Forbidden call: Checkout → Pricing.`
    : `$${total} total · Both calls match the diagram.`;
  run.removeAttribute('aria-disabled');
  bypass.disabled = false;
});

bypass.addEventListener('change', update);
run.disabled = bypass.disabled = false;
update();
