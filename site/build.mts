// Keep toolchains, generated models and publication output out of the checked tree.
import { execFileSync, spawnSync } from 'node:child_process';
import { copyFileSync, cpSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { renderDocs } from './docs.mts';

const root = resolve(import.meta.dirname, '..');
const docs = join(root, 'docs');
const output = process.argv[2] ? resolve(process.argv[2]) : mkdtempSync(join(tmpdir(), 'contortionist-site-'));
if (output === root || output.startsWith(root + '/')) throw Error('Choose a destination outside the repository');
mkdirSync(output, { recursive: true });
if (readdirSync(output).length) throw Error('Choose an empty destination');
const work = mkdtempSync(join(tmpdir(), 'contortionist-build-'));
const target = process.env.CARGO_TARGET_DIR ? resolve(process.env.CARGO_TARGET_DIR) : join(work, 'target');
const cli = join(target, 'debug', 'contortionist');
const likec4 = join(work, 'node_modules', 'likec4', 'bin', 'likec4.mjs');
const operations: Record<string, string> = { Checkout: 'total', Cart: 'subtotal', Pricing: 'cost' };
const modules = Object.keys(operations);
const guide = readFileSync(join(docs, 'guide.html'), 'utf8');
const snippet = guide.match(/<code id="spec">([\s\S]*?)<\/code>/)?.[1];
if (!snippet) throw Error('Missing architecture example in guide.html');
const spec = snippet.replaceAll('&gt;', '>').replaceAll('&lt;', '<').replaceAll('&amp;', '&');

function generate(variant: 'normal' | 'bypass'): string {
  const project = join(work, variant);
  const report = join(work, variant + '-report');
  mkdirSync(project);
  mkdirSync(report);
  writeFileSync(join(project, 'architecture.c4'), spec);
  execFileSync(cli, ['generate', project]);
  for (const name of modules) {
    const source = variant === 'bypass' && name === 'Checkout' ? 'shortcut' : name;
    copyFileSync(join(docs, 'demo', source + '.ts'), join(project, name + '.ts'));
  }
  const result = spawnSync(cli, ['verify', project], { encoding: 'utf8' });
  if (variant === 'normal' ? result.status !== 0 :
      result.status !== 1 || !result.stderr.includes('forbidden dependency Checkout -> Pricing') || !result.stderr.includes('missing dependency Checkout -> Cart')) {
    throw Error(`Unexpected verification result for ${variant}: ${result.stderr}`);
  }
  const model = execFileSync(cli, ['view', project], { encoding: 'utf8' });
  // Project the CLI's own graphs without their outer grouping boxes. No edge list here.
  const views = ['desired', 'observed', 'diff'].map(mode => `
    view site_${mode} {
      title 'Checkout / ${mode} / ${variant}'
      include ${mode}Graph.*
      style * { size xs textSize xl }
      autoLayout LeftRight 80
    }`).join('\n');
  const source = `${model}\nviews {${views}\n}\n`;
  writeFileSync(join(report, 'report.c4'), source);
  execFileSync(process.execPath, [likec4, 'validate', report], { cwd: work, stdio: 'inherit' });
  execFileSync(process.execPath, [likec4, 'gen', 'react', report, '-o', join(work, variant + '.mjs')], { cwd: work, stdio: 'inherit' });
  return source;
}

// Wrap the modules only in the playback bundle. Original implementations
// keep their relative imports and are verified unmodified above.
function stagePlayback(): void {
  const demo = join(work, 'demo');
  mkdirSync(demo);
  copyFileSync(join(docs, 'demo', 'flow.ts'), join(demo, 'flow.ts'));
  for (const name of [...modules, 'shortcut']) {
    copyFileSync(join(docs, 'demo', name + '.ts'), join(demo, `impl-${name}.ts`));
    const component = name === 'shortcut' ? 'Checkout' : name;
    const operation = operations[component];
    writeFileSync(join(demo, name + '.ts'), `
      import { ${operation} as implementation } from './impl-${name}.ts';
      import { instrument } from '../trace.ts';
      export const ${operation} = instrument('${component}', implementation);
    `);
  }
}

try {
  execFileSync('cargo', ['build', '--locked', '--target-dir', target], { cwd: root, stdio: 'inherit' });
  for (const name of ['package.json', 'package-lock.json', 'client.tsx', 'trace.ts']) {
    copyFileSync(join(import.meta.dirname, name), join(work, name));
  }
  execFileSync('npm', ['ci', '--ignore-scripts', '--no-audit', '--no-fund'], { cwd: work, stdio: 'inherit' });
  const normal = generate('normal');
  const bypass = generate('bypass');
  cpSync(docs, output, { recursive: true });
  cpSync(join(root, 'examples'), join(output, 'examples'), { recursive: true });
  writeFileSync(join(output, 'examples', 'checkout.c4.example'), spec);
  writeFileSync(join(output, 'normal.c4'), normal);
  writeFileSync(join(output, 'bypass.c4'), bypass);
  stagePlayback();
  const { build } = createRequire(join(work, 'package.json'))('esbuild');
  const index = renderDocs(output);
  await build({
    entryPoints: [join(import.meta.dirname, 'search.ts')], outfile: join(output, 'search.js'),
    bundle: true, minify: true, format: 'esm', define: { DOC_INDEX: JSON.stringify(index) },
  });
  await build({
    absWorkingDir: work, entryPoints: ['client.tsx'], outfile: join(output, 'diagram.js'),
    bundle: true, minify: true, format: 'esm', jsx: 'automatic',
    define: { 'process.env.NODE_ENV': '"production"', 'import.meta.env.DEV': 'false', 'import.meta.env.MODE': '"production"' },
    legalComments: 'linked',
  });
  console.log(`Static site: ${output}`);
} finally {
  rmSync(work, { recursive: true, force: true });
}
