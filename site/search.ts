// The build embeds only public documentation text. Search never leaves the browser.
declare const DOC_INDEX: { title: string; heading: string; url: string; body: string }[];
const query = document.querySelector<HTMLInputElement>('#query')!;
const chapters = document.querySelector<HTMLElement>('#chapters')!;
const results = document.querySelector<HTMLElement>('#search-results')!;
const menu = document.querySelector<HTMLButtonElement>('#menu')!;
const home = document.querySelector<HTMLAnchorElement>('.brand')!.href;
const expand = (open: boolean) => menu.setAttribute('aria-expanded', String(open));

function search() {
  const words = query.value.trim().toLowerCase().split(/\s+/).filter(Boolean);
  chapters.hidden = words.length > 0;
  results.hidden = !chapters.hidden;
  results.replaceChildren();
  if (!words.length) return;
  const matches = DOC_INDEX.map(section => {
    const title = `${section.title} ${section.heading}`.toLowerCase();
    const body = section.body.toLowerCase();
    const score = words.every(w => title.includes(w) || body.includes(w))
      ? 1 + words.filter(w => title.includes(w)).length : 0;
    return { section, score };
  }).filter(m => m.score).sort((a, b) => b.score - a.score);
  const count = document.createElement('p');
  count.setAttribute('role', 'status');
  count.textContent = matches.length ? `Results (${matches.length})` : 'No matches. Try another term.';
  results.append(count);
  for (const { section } of matches) {
    const link = document.createElement('a');
    link.href = new URL(section.url, home).href;
    link.textContent = section.heading || section.title;
    if (section.heading) {
      const page = document.createElement('small');
      page.textContent = section.title;
      link.append(page);
    }
    results.append(link);
  }
}

menu.hidden = false;
query.hidden = false;
menu.addEventListener('click', () => expand(menu.getAttribute('aria-expanded') !== 'true'));
query.addEventListener('focus', () => expand(true));
query.addEventListener('input', () => { expand(true); search(); });
query.addEventListener('keydown', event => {
  if (event.key === 'Enter') results.querySelector('a')?.click();
  if (event.key === 'Escape') { query.value = ''; search(); expand(false); }
});
document.querySelector('#navigation')!.addEventListener('click', event => {
  if (event.target instanceof Element && event.target.closest('a')) expand(false);
});
