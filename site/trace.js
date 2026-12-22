// This example uses synchronous, single-argument module boundaries. Record
// only calls made during checkout, not the dependencies merely imported.
let recording;

export function instrument(name, implementation) {
  return x => {
    recording?.push({ name, message: `${name} receives ${x} items` });
    const value = implementation(x);
    recording?.push({ name, message: `${name} returns $${value}` });
    return value;
  };
}

export function capture(entry, count) {
  const steps = [];
  recording = steps;
  try {
    return { total: entry(count), steps };
  } finally {
    recording = undefined;
  }
}
