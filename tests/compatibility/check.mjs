// Differential experiment: original JS vs emitted Wasm in Wasmtime and Node.
import assert from 'node:assert/strict';
import { execFile, spawnSync } from 'node:child_process';
import { pipeline } from 'node:stream/promises';
import { promisify } from 'node:util';
import { createHash } from 'node:crypto';
import { corpusVersion, programs as paired, rejected, unimplemented as pending, externalSources, additionalVectors } from './corpus.mjs';
import { mkdir, mkdtemp, readFile, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { suiteInventory } from './suites.mjs';
import { programSources } from './program-sources.mjs';
import { watchdogBudget, corpusWatchdogCounts, assertWithinWatchdog } from './watchdog-budget.mjs';
import {
  readRejectionInventory, validateRejectionInventory, rejectionClassification,
  rejectionExpectation, validateRejectionReport,
} from './rejection-inventory.mjs';
import { observeAdmission, summarizeCensus } from './admission.mjs';

const censusOnly = process.argv[2] === '--census';
assert.equal(process.argv.length, censusOnly ? 3 : 2, 'usage: node tests/compatibility/check.mjs [--census]');
const programs = censusOnly ? [] : paired;
const unimplemented = censusOnly ? [] : pending;
const directory = fileURLToPath(new URL('./', import.meta.url));
const root = fileURLToPath(new URL('../../', import.meta.url));
const binary = join(root, 'target', 'debug', `grunkalunka${process.platform === 'win32' ? '.exe' : ''}`);
const outputRoot = join(root, 'target', 'compatibility-runs');
const { innerMs } = watchdogBudget(corpusWatchdogCounts(programs, rejected));
await mkdir(outputRoot, { recursive: true });
const output = await mkdtemp(join(outputRoot, 'run-'));
let activeFixture = 'inventory';
process.on('uncaughtExceptionMonitor', () => {
  console.error(`FAIL ${activeFixture}; partial artifacts: ${output}`);
});
const seed = 0x4752554en;
const started = performance.now();

const compilerOptions = {
  cwd: directory, encoding: 'utf8', shell: false, timeout: 30_000, maxBuffer: 4 * 1024 * 1024,
};
const execute = promisify(execFile);
async function invokeVariant(args, input) {
  assertWithinWatchdog(performance.now() - started, innerMs);
  const child = execute(binary, args, compilerOptions);
  // Compilation takes no stdin and may exit before a pipe write.
  if (input === undefined) return (await child).stdout;
  // Reap the evaluator and finish its stdin before reporting either error.
  const [result, written] = await Promise.allSettled([
    child, pipeline([input], child.child.stdin),
  ]);
  if (result.status === 'rejected') throw result.reason;
  if (written.status === 'rejected') throw written.reason;
  return result.value.stdout;
}

function runCli(args, input = '') {
  assertWithinWatchdog(performance.now() - started, innerMs);
  const result = spawnSync(binary, args, { ...compilerOptions, input });
  if (result.error) throw result.error;
  assert.equal(result.signal, null);
  return result;
}

function invoke(args, input = '', success = true) {
  const result = runCli(args, input);
  if (success) assert.equal(result.status, 0, `${args.join(' ')}\n${result.stderr}`);
  else {
    assert.notEqual(result.status, 0, `unexpected admission: ${args.join(' ')}`);
    assert.match(result.stderr, /ERROR:/, 'rejection must be an explicit error, not a crash');
  }
  return result;
}

const bytes = new ArrayBuffer(8);
const view = new DataView(bytes);
function bits(value) {
  view.setFloat64(0, value, false);
  return view.getBigUint64(0, false).toString(16).padStart(16, '0');
}
function number(hex) {
  assert.match(hex, /^[0-9a-f]{16}$/);
  view.setBigUint64(0, BigInt(`0x${hex}`), false);
  return view.getFloat64(0, false);
}
function same(expected, actual, details) {
  assert.ok(Number.isNaN(expected) ? Number.isNaN(actual) : Object.is(expected, actual),
    `${details}: expected=${bits(expected)} actual=${bits(actual)}`);
}

const boundary = [0, -0, 1, -1, 2, -2, 1 / 3, Number.MIN_VALUE, -Number.MIN_VALUE,
  2 ** -1022, Number.MAX_VALUE, -Number.MAX_VALUE, Infinity, -Infinity, NaN,
  2 ** 53, -(2 ** 53), 1 + Number.EPSILON, 1 - Number.EPSILON];
const vectors = boundary.flatMap(a => boundary.map(b => [a, b]));
let state = seed;
function randomBits() {
  state = BigInt.asUintN(64, state * 6364136223846793005n + 1442695040888963407n);
  return number(state.toString(16).padStart(16, '0'));
}
for (let i = 0; i < 256; i++) vectors.push([randomBits(), randomBits()]);
vectors.push(...additionalVectors.map(vector => [vector.a, vector.b]));
const input = vectors.map(([a, b]) => `${bits(a)} ${bits(b)}`).join('\n') + '\n';

// Validate the whole selected inventory before executing any fixtures.
const rejectionInventory = validateRejectionInventory(rejected, readRejectionInventory());
const ids = new Set();
const preparedSources = new Map();
function register(id, expectation) {
  assert.match(id, /^[a-z][a-z0-9-]*$/);
  const key = `${expectation}:${id}`;
  assert.ok(!ids.has(key), `duplicate fixture ID: ${key}`);
  ids.add(key);
  return key;
}
for (const program of programs) {
  const [id] = program;
  register(id, 'admitted');
  const sources = programSources(program);
  if (id === 'affine') {
    assert.equal(program[5], undefined, 'affine retains file-backed provenance');
    sources.sourceJS = await readFile(new URL('fixtures/affine.js', import.meta.url), 'utf8');
    sources.sourceTS = await readFile(new URL('fixtures/affine.ts', import.meta.url), 'utf8');
    if (program[4] === undefined) sources.oracleSource = sources.sourceJS;
  }
  preparedSources.set(id, sources);
}
for (const [id, source, extension = 'js', , gap] of rejected) {
  register(id, rejectionExpectation(rejectionClassification(rejectionInventory, id)));
  assert.equal(typeof source, 'string');
  assert.ok(['js', 'ts'].includes(extension));
  if (gap) {
    assert.ok(typeof gap.oracleSource === 'string' && gap.oracleSource.length > 0);
    assert.ok(Array.isArray(gap.args) && gap.args.every(arg =>
      typeof arg === 'number' && Number.isFinite(arg) && !Object.is(arg, -0)), 'gap arguments must be finite numbers without negative zero');
    assert.equal(typeof gap.expected, 'number');
    assert.match(gap.category, /^[a-z][a-z-]+$/);
    assert.match(gap.milestone, /^L[2-5]$/);
    assert.match(gap.entry, /^[a-zA-Z_$][a-zA-Z0-9_$]*$/);
    assert.ok(Array.isArray(gap.prerequisites) && gap.prerequisites.every(item => typeof item === 'string' && item.length > 0));
  }
}
for (const { id, milestone, reason } of unimplemented) {
  register(id, 'unimplemented');
  assert.match(milestone, /^[A-Z][0-9]+$/);
  assert.ok(typeof reason === 'string' && reason.length > 0);
}
assert.ok(Number.isSafeInteger(corpusVersion) && corpusVersion > 0);
const sha256 = data => createHash('sha256').update(data).digest('hex');
const lockfile = await readFile(join(root, 'Cargo.lock'));
const lockedWasmtime = lockfile.toString('utf8').match(/name = "wasmtime"\r?\nversion = "([^"]+)"/);
assert.ok(lockedWasmtime, 'locked Wasmtime version missing');
const runtime = {
  name: process.versions.bun ? 'bun' : 'node',
  version: process.versions.bun ?? process.versions.node,
  versions: process.versions, platform: process.platform, arch: process.arch,
};
async function prepareVariant(name, extension, source) {
  const sourcePath = join(output, `${name}.${extension}`);
  const wasmPath = join(output, `${name}-${extension}.wasm`);
  await writeFile(sourcePath, source, { flag: 'wx' });
  const retainedSource = await readFile(sourcePath);
  assert.equal(sha256(retainedSource), sha256(source), `${name}: retained source changed`);
  const wat = await invokeVariant(['compile', sourcePath, wasmPath, '--print-wat']);
  await writeFile(join(output, `${name}-${extension}.wat`), wat, { flag: 'wx' });
  const wasm = await readFile(wasmPath);
  assert.ok(WebAssembly.validate(wasm));
  const module = new WebAssembly.Module(wasm);
  assert.deepEqual(WebAssembly.Module.imports(module), []);
  assert.deepEqual(WebAssembly.Module.exports(module), [{ name: 'run', kind: 'function' }]);
  const native = new WebAssembly.Instance(module).exports.run;
  const wasmtime = (await invokeVariant(['eval', wasmPath], input)).trim().split(/\r?\n/);
  assert.equal(wasmtime.length, vectors.length, 'missing/extra Wasmtime results');
  return { extension, retainedSource, wasm, native, wasmtime };
}

const observations = [];
const fixtures = [];
let comparisons = 0;
for (const [name, , , expectedResult, , metadata] of programs) {
  activeFixture = `admitted:${name}`;
  const { sourceJS, sourceTS, oracleSource } = preparedSources.get(name);
  if (metadata !== undefined) {
    assert.equal(sourceJS, metadata.sourceJS, `${name}: full JS source ignored`);
    assert.equal(sourceTS, metadata.sourceTS, `${name}: full TS source ignored`);
  }
  const oraclePath = `${name}-oracle.js`;
  await writeFile(join(output, oraclePath), oracleSource, { flag: 'wx' });
  const retainedOracle = await readFile(join(output, oraclePath));
  assert.equal(sha256(retainedOracle), sha256(oracleSource), `${name}: retained oracle changed`);
  const reference = await import(`data:text/javascript;base64,${Buffer.from(oracleSource).toString('base64')}`);
  const modules = [];
  const variants = [];
  // Only the two independent variants of this fixture run concurrently.
  // Compare against the native oracle in source order after both have settled.
  const pair = await Promise.allSettled([
    prepareVariant(name, 'js', sourceJS), prepareVariant(name, 'ts', sourceTS),
  ]);
  for (const result of pair) {
    if (result.status === 'rejected') throw result.reason;
    const { extension, retainedSource, wasm, native, wasmtime } = result.value;
    for (let i = 0; i < vectors.length; i++) {
      const [a, b] = vectors[i];
      const expected = reference.run(a, b);
      const details = `${name}.${extension} seed=${seed.toString(16)} vector=${i} a=${bits(a)} b=${bits(b)}`;
      if (expectedResult !== undefined) same(expectedResult, expected, `${details} independent assertion oracle`);
      same(expected, number(wasmtime[i]), `${details} Wasmtime`);
      same(expected, native(a, b), `${details} ${runtime.name}-Wasm`);
      comparisons += 2;
    }
    variants.push({
      extension, source: `${name}.${extension}`, sourceSha256: sha256(retainedSource),
      wasm: `${name}-${extension}.wasm`, wasmSha256: sha256(wasm),
      wat: `${name}-${extension}.wat`, wasmBytes: wasm.length, vectors: vectors.length,
      engines: ['wasmtime', `${runtime.name}-wasm`], comparisons: vectors.length * 2,
      outcome: 'passed',
    });
    observations.push({ fixture: `${name}.${extension}`, wasmBytes: wasm.length, vectors: vectors.length });
    modules.push(wasm);
  }
  assert.deepEqual(modules[0], modules[1], `${name}: annotation-only variants emitted different bytes`);
  fixtures.push({ id: `admitted:${name}`, expectation: 'admitted', executed: true, outcome: 'passed', expectedResult,
    oracle: { source: oraclePath, sourceSha256: sha256(retainedOracle) }, variants });
  console.log(`PASS ${name}: JS + TS, ${vectors.length} vectors, Wasmtime + ${runtime.name}-Wasm`);
}

// Only explicit curated gap metadata opts into a separate, bounded Node reference.
// Other negatives may be invalid, effectful or nonterminating; never execute them.
for (const [name, source, extension = 'js', diagnostic, gap] of rejected) {
  const classification = rejectionClassification(rejectionInventory, name);
  const expectation = rejectionExpectation(classification);
  activeFixture = `${expectation}:${name}`;
  const sourceFile = `${expectation}-${name}.${extension}`;
  const sourcePath = join(output, sourceFile);
  const wasmPath = join(output, `${expectation}-${name}.wasm`);
  await writeFile(sourcePath, source, { flag: 'wx' });
  const result = runCli(['compile', sourcePath, wasmPath]);
  const admission = observeAdmission(result, wasmPath, expectation, diagnostic);
  let loweringGap;
  if (gap) {
    const oraclePath = `${expectation}-${name}-oracle.js`;
    await writeFile(join(output, oraclePath), gap.oracleSource, { flag: 'wx' });
    const observed = spawnSync(process.execPath, [fileURLToPath(new URL('./gap-oracle.mjs', import.meta.url)),
      Buffer.from(gap.oracleSource).toString('base64'), JSON.stringify(gap.args), gap.entry], {
      cwd: directory, encoding: 'utf8', shell: false, timeout: 5000, maxBuffer: 64 * 1024,
    });
    if (observed.error) throw observed.error;
    assert.equal(observed.signal, null, `${name}: oracle signal`);
    assert.equal(observed.status, 0, `${name}: oracle failed\n${observed.stderr}`);
    const actual = number(observed.stdout);
    same(gap.expected, actual, `${name}: independent gap reference`);
    loweringGap = {
      category: gap.category, milestone: gap.milestone, prerequisites: gap.prerequisites,
      oracle: { executed: true, outcome: 'passed', source: oraclePath, sourceSha256: sha256(gap.oracleSource),
        args: gap.args, entry: gap.entry, expectedBits: bits(gap.expected), actualBits: bits(actual) },
      lowering: { executed: false, outcome: 'not-executed' },
    };
  }
  fixtures.push({
    id: activeFixture, expectation, executed: true, ...admission, classification, loweringGap,
    extension, source: sourceFile, sourceSha256: sha256(source),
    lowering: { executed: false, outcome: 'not-executed' },
  });
}

if (!censusOnly) {
  // Existing output is preserved even for an otherwise valid compilation.
  activeFixture = 'overwrite-sentinel';
  const sentinel = join(output, 'sentinel.wasm');
  await writeFile(sentinel, 'preserve me', { flag: 'wx' });
  invoke(['compile', join(output, 'affine.js'), sentinel], '', false);
  assert.equal(await readFile(sentinel, 'utf8'), 'preserve me');

  activeFixture = 'affine-demo';
  const affine = new WebAssembly.Instance(new WebAssembly.Module(await readFile(join(output, 'affine-ts.wasm'))));
  assert.equal(affine.exports.run(4, 1), 3);
  assert.equal(number(invoke(['eval', join(output, 'affine-ts.wasm')], `${bits(4)} ${bits(1)}\n`).stdout.trim()), 3);
}
activeFixture = 'report-inventory';
for (const gap of unimplemented) {
  fixtures.push({
    ...gap, id: `unimplemented:${gap.id}`, expectation: 'unimplemented', executed: false,
    outcome: 'not-executed', milestone: `docs/milestones.md`,
    milestoneId: gap.milestone,
  });
}
assert.equal(fixtures.length, ids.size, 'missing/extra fixture results');
assert.deepEqual(new Set(fixtures.map(fixture => fixture.id)), ids);
assert.equal(fixtures.filter(fixture => fixture.expectation === 'admitted').length, programs.length);
assert.ok(fixtures.filter(fixture => fixture.expectation === 'admitted').every(fixture =>
  fixture.variants.length === 2 && new Set(fixture.variants.map(variant => variant.extension)).size === 2));
assert.equal(observations.length, programs.length * 2);
assert.equal(comparisons, programs.length * 2 * vectors.length * 2);
assert.equal(fixtures.filter(fixture => fixture.loweringGap).length,
  rejected.filter(fixture => fixture[4]).length, 'missing lowering gap observations');
const census = summarizeCensus(fixtures);
const contractRejections = fixtures.filter(row => row.expectation === 'rejected').length;
const report = {
  schemaVersion: 2, scope: censusOnly ? 'numeric-census' : 'numeric-replay', corpusVersion, census, runtime,
  rejectionInventory: { schemaVersion: 1, groups: structuredClone(rejectionInventory.groups) },
  compiler: { binarySha256: sha256(await readFile(binary)), lockfileSha256: sha256(lockfile), lockedWasmtimeVersion: lockedWasmtime[1] },
  fixtures,
  counts: { admitted: programs.length, rejected: contractRejections, advisory: census.rows, unimplemented: unimplemented.length,
    curatedReferences: fixtures.filter(fixture => fixture.loweringGap).length },
  modules: observations, comparisons,
};
if (!censusOnly) Object.assign(report, {
  externalSources, externalSuites: suiteInventory(fixtures),
  seed: seed.toString(16), vectorsPerModule: vectors.length,
  additionalVectors: additionalVectors.map(({ id, a, b }) => ({ id, a: bits(a), b: bits(b) })),
  overwritePreserved: true, demo: { input: [4, 1], output: 3 },
});
validateRejectionReport(report, rejectionInventory);
await writeFile(join(output, 'report.json'), JSON.stringify(report, null, 2) + '\n', { flag: 'wx' });
console.log(`PASS ${contractRejections} contract rejections; ${report.counts.curatedReferences} independent native references`);
console.log(`Numeric census: ${census.programs} distinct advisory programs (${census.rows} rows), ${census.rejected} rejected, ${census.compiled} compiled without execution`);
for (const { reason, programs } of census.byGroup) console.log(`  ${programs} blocked: ${reason}`);
for (const row of fixtures) {
  if (row.expectation === 'advisory' && row.outcome === 'compiled') console.log(`  compiled: ${row.id}`);
}
if (!censusOnly) {
  console.log(`PASS ${comparisons} numeric comparisons; overwrite preserved`);
  console.log('DEMO: affine.ts -> Wasm; run(4, 1) = 3');
}
console.log(`Artifacts and report: ${output}`);
