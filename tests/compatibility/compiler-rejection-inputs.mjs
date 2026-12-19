// The compiler integration test consumes the same sources as the full CLI replay.
import { rejected } from './corpus.mjs';
import { valueRejected } from './primitive-values.mjs';
import { readRejectionInventory, validateRejectionInventory, rejectionClassification, rejectionExpectation } from './rejection-inventory.mjs';

const inventory = validateRejectionInventory(rejected, readRejectionInventory());
const inputs = rejected.map(([id, source, language = 'js', diagnostic]) => {
  const expectation = rejectionExpectation(rejectionClassification(inventory, id));
  return { id, source, language, profile: 'numeric', expectation,
    diagnostic: expectation === 'rejected' ? diagnostic : undefined };
});
for (const { id, sourceJS, sourceTS } of valueRejected) {
  for (const [language, source] of [['js', sourceJS], ['ts', sourceTS]]) {
    inputs.push({ id, source, language, profile: 'value', expectation: 'advisory' });
  }
}
// Match the UTF-8 files written by the CLI replay for lone surrogate code units.
for (const fixture of inputs) fixture.source = fixture.source.toWellFormed();
process.stdout.write(JSON.stringify(inputs));
