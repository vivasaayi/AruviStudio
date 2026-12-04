// Compare the complete known speech fixture, allowing one recognition error.
// This is a smoke-test threshold, not a general measure of model accuracy.
export function fixtureWordErrors(actual, expected) {
  const words = (text) => text.toLowerCase().match(/[\p{L}\p{N}]+/gu) ?? [];
  const source = words(expected);
  const result = words(actual);
  let previous = Array.from({ length: result.length + 1 }, (_, i) => i);
  for (let i = 0; i < source.length; i++) {
    const current = [i + 1];
    for (let j = 0; j < result.length; j++) {
      current.push(Math.min(current[j] + 1, previous[j + 1] + 1,
        previous[j] + (source[i] === result[j] ? 0 : 1)));
    }
    previous = current;
  }
  return previous[result.length];
}
