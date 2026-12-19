import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync, statSync } from 'node:fs';
import { basename } from 'node:path';

// A compilation probe never invokes a guest. Some inputs throw, mutate globals
// or do not terminate. Only curated oracles opt into execution elsewhere.
export function observeAdmission(result, wasmPath, expectation, diagnostic) {
  assert.ok(['advisory', 'rejected'].includes(expectation));
  if (result.error) throw result.error;
  assert.equal(result.signal, null);
  if (result.status === 0) {
    assert.equal(expectation, 'advisory', `unexpected admission: ${wasmPath}`);
    const wasm = readFileSync(wasmPath);
    assert.ok(WebAssembly.validate(wasm), `invalid emitted module: ${wasmPath}`);
    return { outcome: 'compiled', exitStatus: 0, artifactAbsent: false,
      wasm: basename(wasmPath), wasmSha256: createHash('sha256').update(wasm).digest('hex') };
  }
  assert.equal(result.status, 1, 'expected explicit compiler error');
  assert.match(result.stderr, /^ERROR: \S/m);
  assert.equal(result.stdout, '');
  assert.equal(statSync(wasmPath, { throwIfNoEntry: false }), undefined, `artifact after rejection: ${wasmPath}`);
  if (expectation === 'rejected' && diagnostic) {
    assert.ok(result.stderr.includes(diagnostic), `wrong rejection for ${wasmPath}: ${result.stderr}`);
  }
  return { outcome: expectation === 'advisory' ? 'rejected' : 'passed',
    diagnostic: result.stderr.trim(), exitStatus: 1, artifactAbsent: true };
}

// The reviewed feature group and the first diagnostic answer different
// questions. Keep the original diagnostic on the fixture, including its span.
export function summarizeCensus(fixtures) {
  const rows = fixtures.filter(row => row.expectation === 'advisory');
  const unique = new Map();
  for (const row of rows) {
    const key = row.extension + ':' + row.sourceSha256;
    assert.ok(['compiled', 'rejected'].includes(row.outcome), `missing admission outcome: ${row.id}`);
    const previous = unique.get(key);
    if (previous) {
      assert.equal(row.outcome, previous.outcome, `inconsistent admission: ${row.id}`);
      assert.equal(row.classification.group, previous.classification.group, `ambiguous group: ${row.id}`);
    } else {
      unique.set(key, row);
    }
  }
  const blocked = [...unique.values()].filter(row => row.outcome === 'rejected');
  function rank(key) {
    const counts = new Map();
    for (const row of blocked) {
      const reason = key(row);
      counts.set(reason, (counts.get(reason) ?? 0) + 1);
    }
    return [...counts].map(([reason, programs]) => ({ reason, programs }))
      .sort((a, b) => b.programs - a.programs || a.reason.localeCompare(b.reason, 'en'));
  }
  return {
    rows: rows.length, programs: unique.size, rejected: blocked.length,
    compiled: unique.size - blocked.length,
    byGroup: rank(row => row.classification.group),
    byDiagnostic: rank(row => row.diagnostic.replace(/^ERROR: (?:unsupported at bytes \d+\.\.\d+: )?/, '')),
  };
}
