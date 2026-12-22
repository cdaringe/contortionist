// When Pages also publishes from a branch, its raw docs can overwrite the
// generated site. On Actions-only repositories there is no such run to wait for.
import { execFileSync } from 'node:child_process';
import { setTimeout as delay } from 'node:timers/promises';

const { GITHUB_REPOSITORY, GITHUB_SHA } = process.env;
if (!GITHUB_REPOSITORY || !GITHUB_SHA) throw Error('Expected a GitHub Actions run');
const endpoint = `repos/${GITHUB_REPOSITORY}/actions/runs?head_sha=${GITHUB_SHA}`;
type Run = { path: string; status: string; html_url: string };

while (true) {
  const response = execFileSync('gh', ['api', endpoint], { encoding: 'utf8' });
  const { workflow_runs }: { workflow_runs: Run[] } = JSON.parse(response);
  const publisher = workflow_runs.find(run =>
    run.path === 'dynamic/pages/pages-build-deployment' && run.status !== 'completed'
  );
  if (!publisher) break;
  console.log(`Waiting for the branch publisher: ${publisher.html_url}`);
  await delay(10_000);
}
