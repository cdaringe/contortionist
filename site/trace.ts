// This example uses synchronous, single-argument module boundaries. Record
// only calls made during checkout, not the dependencies merely imported.
type Run = (count: number) => number;
type Step = { name: string; message: string };
let recording: Step[] | undefined;

export function instrument(name: string, implementation: Run): Run {
  return x => {
    recording?.push({ name, message: `${name} receives ${x} items` });
    const value = implementation(x);
    recording?.push({ name, message: `${name} returns $${value}` });
    return value;
  };
}

export function capture(entry: Run, count: number) {
  const steps: Step[] = [];
  recording = steps;
  try {
    return { total: entry(count), steps };
  } finally {
    recording = undefined;
  }
}
