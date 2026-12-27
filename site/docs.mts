import { existsSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

// Reading order, navigation, breadcrumbs and search all use this catalog.
const catalog = {
  '': ['index.html'],
  'Tutorials': ['guide.html', 'tutorials/rust.html'],
  'How-to guides': ['how-to/install.html', 'how-to/ci.html', 'how-to/api-client.html', 'how-to/services.html'],
  'Reference': ['reference/cli.html', 'reference/model.html', 'examples.html'],
  'Explanation': ['what/index.html', 'how-it-works/index.html'],
};
const repository = 'https://github.com/cdaringe/contortionist';
const escape = (s: string) => s.replaceAll('&', '&amp;').replaceAll('"', '&quot;').replaceAll('<', '&lt;').replaceAll('>', '&gt;');
const text = (html: string) => html.replace(/<[^>]+>/g, ' ').replace(/\s+/g, ' ').trim()
  .replaceAll('&gt;', '>').replaceAll('&lt;', '<').replaceAll('&amp;', '&');

// Source articles are HTML fragments with one h1, a lead paragraph and h2 sections.
function article(output: string, group: string, file: string) {
  const source = readFileSync(join(output, file), 'utf8');
  const title = source.match(/<h1>(.*?)<\/h1>/)?.[1];
  const lead = source.match(/<p class="dek">(.*?)<\/p>/)?.[1];
  if (!title || !lead) throw Error(`Missing heading or introduction: ${file}`);
  const sections: { id: string; heading: string }[] = [];
  const body = source.replace(/<h2(?: id="([^"]+)")?>(.*?)<\/h2>/g, (_, anchor, content) => {
    const heading = text(content);
    const id = anchor || heading.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/-$/, '');
    sections.push({ id, heading });
    return `<h2 id="${id}">${content}<a class="permalink" aria-label="Link to ${escape(heading)}" href="#${id}">¶</a></h2>`;
  });
  return { file, group, title, body, sections, description: text(lead), url: file.replace(/index\.html$/, '') };
}

export function renderDocs(output: string) {
  const pages = Object.entries(catalog).flatMap(([group, files]) => files.map(file => article(output, group, file)));
  const files = readdirSync(output, { recursive: true }).filter(file => file.endsWith('.html'));
  for (const file of files) {
    if (pages.filter(p => p.file === file.replaceAll('\\', '/')).length !== 1) {
      throw Error(`Expected exactly one catalog entry for ${file}`);
    }
  }
  const index = pages.flatMap(page => page.body.split(/(?=<h2 id=")/).map((section, i) => {
    const part = page.sections[i - 1];
    return { title: page.title, heading: part?.heading ?? '', url: page.url + (part ? '#' + part.id : ''),
      body: text(section).replaceAll(' ¶', '') };
  }));
  const documents = new Map<string, string>();
  for (const [i, page] of pages.entries()) {
    const root = '../'.repeat(page.file.split('/').length - 1) || './';
    const trail = page.group ? ` / ${page.group} / ${page.title}` : ' / Overview';
    const nav = Object.keys(catalog).map(group => {
      const links = pages.filter(p => p.group === group).map(p => {
        const active = p === page;
        const toc = active && group ? p.sections.map(s => `<a href="#${s.id}">${escape(s.heading)}</a>`).join('') : '';
        return `<a href="${root}${p.url}"${active ? ' aria-current="page"' : ''}>${p.title}</a>${toc ? `<div class="toc">${toc}</div>` : ''}`;
      });
      return `${group ? `<p>${group}</p>` : ''}${links.join('\n')}`;
    }).join('\n');
    const prev = pages[i - 1];
    const next = pages[i + 1];
    const html = `<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <meta name="description" content="${escape(page.description)}">
  <title>${page.title} · Contortionist docs</title>
  <link rel="icon" href="${root}mark.svg">
  <link rel="stylesheet" href="${root}style.css">
  <script type="module" src="${root}search.js"></script>
  ${page.body.includes('id="scene"') ? `<script type="module" src="${root}diagram.js"></script>` : ''}
</head>
<body>
<a class="skip" href="#content">Skip to content</a>
<aside class="rail" aria-label="Documentation">
  <div class="mast">
    <a class="brand" href="${root}"><img src="${root}mark.svg" alt="" width="28" height="28">contortionist</a>
    <button id="menu" aria-expanded="false" aria-controls="navigation" hidden>Menu</button>
    <input type="search" id="query" placeholder="Search docs" aria-label="Search docs" autocomplete="off" hidden>
  </div>
  <div id="navigation">
    <nav id="search-results" aria-label="Search results" hidden></nav>
    <nav id="chapters" aria-label="Documentation pages">${nav}</nav>
    <a class="project" href="${repository}">GitHub ↗</a>
  </div>
</aside>
<div class="reader">
  <header class="crumbs"><a href="${root}">Docs</a>${trail}<a class="source" href="${repository}/blob/main/docs/${page.file}">View source</a></header>
  <main id="content" tabindex="-1">${page.body}</main>
  <footer class="pager">
    ${prev ? `<a rel="prev" href="${root}${prev.url}">← Previous<span>${prev.title}</span></a>` : ''}
    ${next ? `<a rel="next" href="${root}${next.url}">Next →<span>${next.title}</span></a>` : ''}
  </footer>
</div>
</body>
</html>\n`;
    documents.set(page.file, html);
    writeFileSync(join(output, page.file), html);
  }
  // Check the published tree, including legacy anchors and generated downloads.
  for (const [file, html] of documents) {
    const ids = [...html.matchAll(/\sid="([^"]+)"/g)].map(m => m[1]);
    if (new Set(ids).size !== ids.length) throw Error(`Duplicate id in ${file}`);
    for (const [, href] of html.matchAll(/\shref="([^"]+)"/g)) {
      const url = new URL(href, 'https://docs.local/project/' + file);
      if (url.origin !== 'https://docs.local') continue;
      const path = url.pathname.slice('/project/'.length);
      const target = url.pathname.endsWith('/') ? path + 'index.html' : path;
      if (!url.pathname.startsWith('/project/') || !existsSync(join(output, target)) ||
          (url.hash && !documents.get(target)?.includes(`id="${url.hash.slice(1)}"`))) {
        throw Error(`Broken link in ${file}: ${href}`);
      }
    }
  }
  return index;
}
