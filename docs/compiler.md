# Numeric compiler and runtime

> **Policy change, 2026-11-13.** Under [ADR 0023](adr/0023-poc-change-policy-and-gap-tests.md)
> a rejection is a build-failing test only for invalid source, explicit resource
> limits and denied capabilities. Rejections of valid but unimplemented source
> described on this page are known gaps: advisory, free to delete or convert
> when they block a change, and not to be extended. Text below that says such
> input "must" be rejected or keep its diagnostic describes the old practice.

The separate [experimental async profile](async.md) preserves represented values
through await continuations and host Promise jobs. Its traced managed storage
also retains objects, arrays, Strings, functions and captured cells across
suspension and related child activations. Managed Promise payloads and public
reference results remain separate limits. Async admission does not change this
numeric profile's synchronous return contract or its rejection inventory.

**Maintained implementation at development version 0.0.1:** Oxc parses JS/TS, a custom lowering
pass builds and verifies [typed numeric regions](ir.md), then emits WAT. `wat`
encodes it into real Wasm bytes, and Wasmtime executes them.
Node supplies an independent original-JS reference and a second Wasm engine.

The compiler also has a [WasmGC managed-value path](managed-values.md) through
this same IR: objects, sparse arrays, lossless Strings, aliases, identity,
checked property operations, helpers, closures and collection/String builtins.
Its public numeric/primitive boundary and source-proof requirements remain
explicit. Consult the [feature train](javascript-feature-train.md) and dedicated
feature contracts for current managed admission; the numeric-only descriptions
below do not describe the complete implemented source surface.

[Synchronous source errors](synchronous-errors.md) propagate primitive
throws through named helpers and closures to the nearest enclosing catch.
Cleanup can preserve or replace a pending completion. A private Wasm result
carries the throw across calls. The public entry still requires a normal return.

Numeric/primitive IR cells retain a fixed `Number`, `Predicate` or `General` type. Source lowering
keeps Number and immutable Boolean const cells scalar where admitted;
General const/let cells hold the represented primitive kinds.
In the default numeric profile, all entry/helper parameters and returns remain
Number-only. Known primitives retain those layouts; the separate managed-object
path boxes values only at managed boundaries and adds traced reference cells.
See the [bounded source contract](#immutable-boolean-predicate-locals).

## Managed bindings and iteration

Local `const` and `let` declarations support nested and mixed
[object](object-binding-patterns.md) and [array](array-binding-patterns.md) binding
patterns, including defaults on leaves or whole nested patterns, static identifier,
String and numeric property names, array elisions, empty patterns, object rest,
and array rest targeting an identifier or a nested object/array pattern.
They work in ordinary declarations and traditional `for`
initializers. [Intrinsic-array `for...of`](array-iteration.md) also accepts these
patterns in a `const` or `let` head, completing every leaf before the loop body
and allocating fresh cells for captured leaves each iteration.

An initializer or iterable expression executes once. Nested selections retain
their original receivers across later mutations and supported suspension.
Defaults run only for Undefined and complete before the next selection; earlier
leaves are visible to later defaults. Every array pattern owns independent live
length and exhaustion state, including when descendant defaults mutate an
ancestor array. An abrupt default stops the remaining pattern and, in a loop
head, prevents entry into the body.

Array rest consumes the remaining positions into a fresh dense array after
earlier defaults finish. Holes become own Undefined entries, references retain
identity and element slots are independent of the source. Rest preserves the
saved receiver and persistent exhaustion state. Its result is a proven Array;
iteration and indexed reads can use independently proven suffix element kinds.

Every receiver needs a positive source proof of its object or array kind.
Unknown, nullable and incompatible alternatives remain conservative, including
through aliases, helpers and captures. A binding default replaces only a proven
Undefined alternative with its fallback's alternatives; known missing fields or
array holes can therefore retain a proven fallback kind. A default or TypeScript
annotation does not erase unknown alternatives. Selected values retain the managed
carrier, so selected Numbers do not acquire numeric unboxing. The existing
128-source-local budget counts identifier leaves, and iterative pattern
processing admits at most 128 nested object/array container levels.

Object rest copies remaining own enumerable data properties into a fresh ordinary
object. Computed binding keys are admitted for source-proven null-prototype
dictionaries when the key is a proven String; ordinary-object binding keys stay
static. Parameter/assignment patterns, general key coercion and primitive RHS
coercion remain outside this admission.
Iteration supports source-proven arrays with their intrinsic iterator and
Strings by Unicode code point. String loops use identifier bindings. General
iterables, `for-in`, `for await...of` and `var` or assignment heads remain
separate work. These features do not change the public call ABI.

## Expression evaluation control

Number, Predicate, discarded evaluation and arithmetic-operand conversion use one
[explicit pending-work evaluator](../crates/grunkalunka-compiler/src/lower/evaluate.rs).
Requests borrow original AST nodes; a cursor owns unfinished child regions, and
continuations own completed children until their parent operation is emitted.
Evaluation modes, original depth charges, first diagnostics, snapshots and region
allocation order retain their existing source contract. This changes evaluator
control flow, not source admission, IR types or the public compile API. Later
shared-IR managed values extend admitted source operations independently;
see [managed values](managed-values.md).

The [decision and alternatives](adr/0001-explicit-evaluator-control.md) distinguish
this maintained implementation from the disposable feasibility study.
Evaluator requests do not recursively enter the evaluator. Later
[stack-depth hardening](https://github.com/tseguine/grunkalunka/issues/281)
also changed selected statement/expression classification, IR verification and
structured emission, owned-region teardown and async-control walks to iterative
execution. Parsing/semantic analysis, remaining special-case traversals, debug
paths and guest execution still require separate review; this is no whole-frontend
liveness, heap bound, portability or performance claim.

## Replay

From the repository root, with current Rust stable and Node available:

```sh
# First setup only; subsequent verification is offline and locked:
cargo fetch --locked --manifest-path spikes/001-frontend-semantics/Cargo.toml
cargo fetch --locked
# Build the PoC, screen dependency metadata, and run comparisons:
node scripts/poc.mjs
# Also run both experiments' formatting and lint checks:
node scripts/check.mjs
```

The package script `npm run poc` is wired to the same replay. The workstation's
npm launch issue from spike001 remains unresolved, so the direct Node command is
the verified path. Bun and other platforms have not been exercised.

The harness prints a new root `target/compatibility-runs/run-*` directory containing every input,
emitted `.wat` and `.wasm`, rejection fixture, and `report.json`. Keep the printed
directory for inspection while diagnosing a run. Replay directories are disposable:
capture useful findings in tests or concise notes, then remove obsolete runs.
No servers, ports or background services are used.

### Compatibility corpus and report

[corpus.mjs](../tests/compatibility/corpus.mjs) is the executable source of truth
for the corpus version, admitted fixtures and recorded gaps; an executed
`report.json` supplies the replay counts and provenance. For a dated reference,
**corpus 84 (2026-10-27)** contained 1,949 numeric JS/TS pairs, 175 primitive-profile
pairs, 849 rejection fixtures and five explicitly unexecuted feature groups.
These counts are a historical snapshot, not a live compatibility percentage.

At that snapshot, the source-bound [rejection inventory](../tests/compatibility/rejection-inventory.json)
classified 849 rejections in 54 groups: 31 invalid sources in the selected strict
Module dialect, 144 explicit resource restrictions and 674 open requirements.
Each record pins its fixture ID, JS/TS extension, `module-strict` source mode and
original UTF-8 source hash. Group evidence names the applicable ECMAScript rule,
official TypeScript syntax reference or explicit source-budget contract. A compiler
diagnostic alone does not establish source invalidity. TypeScript assessments do
not add a type checker or treat contradictory annotations as syntax errors.

The harness validates complete, exact inventory coverage before executing fixtures.
Its additive `rejectionInventory` report field carries the group assessments,
descriptive feature dependencies, harness needs and observable completion criteria.
Each rejection result records its resolved `classification` and a separate
`lowering: { executed: false, outcome: 'not-executed' }`; a passing rejection check
is not compiled language support. Final report validation rejects missing or changed
classification. Only explicitly opted-in curated gap oracles execute independently in Node.
Other rejection sources may be invalid, effectful or nonterminating and are not
executed as JavaScript; rejection success never establishes lowering support.

Corpus 5 includes 24 executed pairs and eight specific admission rejections adapted
from a pinned [TypeScript arithmetic fixture](../tests/compatibility/typescript/README.md).
The report records their upstream source, revision, hashes and ID/line mappings in
`externalSources`. These numeric adaptations do not claim upstream type conformance.

Corpus 6 also includes [four Test262 numeric adaptations](../tests/compatibility/test262/README.md),
covering 18 original assertions with independent zero-success checks.

Corpus 7 adds an [instrumented Mandelbrot orbit](../tests/compatibility/benchmarks-game/README.md)
with a separate original-loop JS oracle and ten named input pairs. Every fixture
retains its oracle source and hash separately from JS/TS compilation inputs.

Corpus 8 adds seven finite composition regressions for ordered operand writes,
comparison RHS effects after NaN, ternary state, per-entry initializer effects,
terminal loop-condition effects and restoration of written shadow bindings.
These exercise the existing numeric admission; they do not add language support.

Corpus 9 adds [72 lowering-gap references](lowering-gaps.md). Each runs independently
in Node against a specified result, then requires the current compiler's specific
rejection and absence of an artifact. Reports distinguish successful reference
execution from unexecuted lowering; these cases do not count as compiler support.

Corpus 10 promotes compound assignment, prefix/postfix increments and parenthesized
write statements into numeric support. Twenty-eight paired regressions cover all
four compound arithmetic operators, increments/decrements, result snapshots, RHS
ordering, lexical mutation and terminal loop-condition effects. That run left
68 reference-validated gaps.

Corpus 11 promotes the four TypeScript expression-wrapper gaps into 28 admitted
JS/TS pairs, including nested wrappers, side effects, predicates, depth bounds,
and four combinations with compound assignment and prefix/postfix updates.
The obsolete type-assertion rejection is retired; 35 focused boundary rejections
check unsupported operands, targets, statements, initialization and nesting.
That run left 64 lowering-gap references.

Corpus 12 adds 15 numeric comma-sequence regressions plus two TS-wrapper
compositions. Every operand runs left to right and the final operand supplies the
value. In a predicate position, the final operand may be a comparison; preceding
operands remain numeric. At that stage, comma statements were rejected. That run left 63 reference-validated gaps.

Corpus 13 adds 19 paired numeric `&&`/`||` programs, including two TS-wrapper
compositions. Left operands execute once; the RHS executes only when selected,
and the result is an operand snapshot rather than a normalized Boolean. Both
operands must remain numeric, including in predicate positions. Nullish coalescing
and Boolean operands remain rejected. That run left 61 reference-validated gaps.

Corpus 14 promotes numeric `for` loops with 24 paired programs and 30 boundary
rejections. The original `gap-for` reference and obsolete blanket `for-loop`
rejection are retired. That run left 60 lowering-gap references.

Corpus 15 adds 16 paired Boolean-literal condition cases, including finite
`for` conditions. `true` and `false` produce typed predicates in conditions and
final predicate-position comma operands; source locals and returns stay numeric.
Boolean-valued ternary arms, Boolean equality operands and Boolean logical
operands remain rejected. That run still contained 60 reference-validated gaps.

Corpus 16 promotes numeric `do...while` loops with 21 paired programs and 18
boundary rejections. The original `gap-do` reference and blanket `do-loop`
rejection are retired. That run left 59 lowering-gap references.

Corpus 17 adds 15 paired logical-negation cases. `!` accepts an admitted predicate
or numeric truthiness input and produces a predicate, with its operand evaluated
once. Nested negation, negated comparisons and loop conditions are included.
The `gap-unary-not` reference is promoted; that run left 58 lowering-gap references.
Numeric locals, arithmetic and returns still reject Boolean values.

Corpus 18 admits Number-only `==` and `!=` predicates with 19 paired programs
and 20 boundary rejections. The numeric loose-equality rejection and
`gap-loose-inequality` reference are promoted; coercive equality remains rejected.
That run left 57 lowering-gap references.
Corpus 19 adds 21 paired logical-condition cases. `&&` and `||` may combine
numeric truthiness, comparisons, Boolean literals and negation in predicate
positions. The left operand runs once and the right runs only when selected;
both source operands must still satisfy admission. Numeric value expressions
retain their original selected operand rather than a normalized Boolean.
Boolean locals/returns, Boolean-valued ternary arms and equality operands remain
outside admission. That run retained 57 lowering-gap references.

Corpus 20 admits discarded numeric expression statements with 20 paired programs
and 20 boundary rejections. Three numeric-statement and four whole-TypeScript-wrapper
rejections are promoted. The lowering-gap frontier remains 57 references.

Corpus 21 adds 19 paired conditional-predicate cases. In predicate positions,
ternaries may select Boolean, comparison, negation or numeric-truthiness arms.
The test runs once and only the selected arm executes, while both arms undergo
source admission. Numeric-value ternaries keep numeric arms. Boolean locals,
returns, arithmetic and equality operands remain unsupported. The original
Boolean-conditional rejection is promoted; the 57 gap references are unchanged.

Corpus 22 admits empty statements with 12 paired programs and eight boundary
rejections. The former `statement-empty` rejection is promoted. The gap frontier
remains 57 references.

Corpus 23 admits multiple initialized numeric `let`/`const` declarators, including
`for` headers. Eighteen paired programs cover left-to-right initialization,
earlier-binding dependencies, lexical shadowing, effects and source budgets.
Each initializer runs before its binding becomes available; later initializers
may use earlier bindings. Twenty-one boundary rejections preserve TDZ, numeric
admission and cumulative limits. The multiple-declarator gap is promoted, leaving
56 reference cases.

Corpus 24 admits unresolved `Infinity` and `NaN` reads as numeric constants.
Nineteen paired programs cover values, effects, shadowing, scope restoration,
TypeScript erasure and depth bounds; 32 boundary rejections preserve TDZ (including
later declarators), write, exact-name and property-access restrictions. The two former global-value gap
references are promoted, leaving 54 lowering-gap references.

Corpus 25 admits unlabelled `break` in while/for/do bodies. Twenty paired
programs cover nearest-loop targeting, nested blocks/branches, skipped for steps
and do tests, mixed break/return paths, body initialization and source budgets.
Eighteen boundary rejections preserve whole-AST admission, guaranteed-abrupt tail
rejection and numeric return coverage. Four old break rejections are promoted.
A finite mutation retaining an outer break target instead of the nearest target
emits valid Wasm but changes the nested-loop result from 33 to 1; the regression
detects it. That run left 53 reference gaps. Continue and labelled control remained
unsupported.

Corpus 26 admits unlabelled `continue` in while/for/do bodies. Twenty-seven paired
programs cover nearest-loop targeting, outer-target restoration, for updates, do
tests, mixed abrupt paths, lexical initialization and exact source budgets.
Twenty-six boundary rejections preserve numeric headers, whole-source admission,
return coverage and the remaining control exclusions. Four finite continue
rejections are promoted; the old potentially infinite while-continue rejection is
retired without executing its source. That run left 52 reference gaps.

Corpus 27 admits Oxc-recognized module/function directive prologues. Nineteen
paired full-source programs retain their exact JS/TS module text, covering strict,
unknown, escaped, repeated, ASI and comment-separated directives plus shared source
budgets. Twenty-two boundary rejections preserve strict syntax diagnostics,
non-prologue string rejection, the entry contract and hashbang refusal. The two
reference gaps and two ordinary directive rejections are promoted, leaving 50
reference gaps. Skipping directive charges wrongly admits 257 statements and is
detected; ignoring full-source overrides fails the source-construction tests.

Corpus 28 admits numeric unary `~` with 21 paired programs and 20 boundary
rejections. The former `gap-bit-not` reference is promoted, leaving 49 reference
gaps. Operands truncate toward zero and wrap modulo `2^32`; NaN, infinities and
signed zero convert to zero before complement, producing -1. The result remains
a Number. That unit left Boolean, string and BigInt operands, binary bitwise operators
and shifts outside admission. A full-source directive/postfix-update case checks
that directives erase while the complement operand still runs once.

Corpus 29 admits only hashbang comments recognized by Oxc at the start of the
unchanged source. Eighteen paired full-source programs cover empty and Unicode
comments, LF/CR/CRLF/LS/PS endings, directives, effects and source budgets. The
former `gap-hashbang`, ordinary hashbang and directive/hashbang rejections are
promoted, leaving 48 reference gaps. Twenty-two new boundary rejections preserve
misplaced/BOM-prefixed hashbang syntax errors, the entry contract, unsupported
bodies and original-source limits. Restoring the refusal, stripping a leading BOM
or charging a hashbang as a statement is detected by finite mutation probes.

Corpus 30 admits Number-only binary `&`, `|` and `^` with 30 paired programs and
30 boundary rejections. Three reference gaps and the ordinary bitwise rejection
are promoted, leaving 45 reference gaps. Both operands execute eagerly, left to
right, with the left value captured before RHS effects. Each operand truncates and
wraps to 32 bits; the signed result converts back to a Number, with positive zero.
That unit left shifts, bitwise compound assignments and mixed-type coercion outside admission.
One full-source case combines a hashbang and module/function directives with a
RHS write, preserving the captured left value and the exact original JS oracle.

Corpus 31 admits Number-only `<<`, `>>` and `>>>` with 34 paired programs and 31
boundary rejections. Three reference gaps and the bitwise/shift composition
rejection are promoted, leaving 42 reference gaps. Counts use their low five bits
after truncation and wrapping. `<<` and `>>` return signed numeric results; `>>>`
zero-fills and returns an unsigned Number. That unit left bitwise/shift compound
assignments and mixed-type coercion outside admission.

Corpus 32 admits TypeScript parameter, return and local annotations as unvalidated
metadata. Twenty-three paired programs cover unknown and contradictory types,
compound types, unresolved names, type queries, source effects and budgets.
Four ordinary annotation rejections are promoted; the 42 reference gaps are
unchanged. Twenty-four new rejections preserve runtime numeric admission,
binding/parameter restrictions, parser/semantic diagnostics and source limits.
Restoring a number-only local annotation guard is detected by the artifact test.
The original annotated AST remains available through compilation; no early
stripping, checker, persistent metadata API or optimization is introduced. A full-source
composition case combines unknown/compound annotations with an unsigned shift
whose RHS writes its left binding, retaining the captured left value.

Corpus 33 admits Number-only `&=`, `|=`, `^=`, `<<=`, `>>=` and `>>>=` by mapping
them to the existing Binary operations. Thirty-nine paired programs and 29 boundary
rejections cover target snapshots, stored/yielded results, RHS effects, unsigned
results, wrappers, finite loops and source budgets. Ten ordinary rejections are
promoted; the curated frontier remains 42 gaps. Remainder, power, logical and
nullish assignments and unsupported targets remain rejected.

Corpus 34 admits explicit TypeScript aliases and interfaces as statements,
including direct named exports and default interface exports. Thirty-six paired
programs and 40 new rejections cover module/function/block positions, declared
and generic forms, type/value names, abrupt tails and source budgets. The former
`gap-type-alias` and two annotation/declaration rejections are promoted, leaving
41 reference gaps. Type declarations consume one statement each, including export
wrappers, but no runtime locals, expressions or IR. Omitting their charge and
admitting arbitrary runtime statements past an abrupt completion are detected by
finite mutations. The original AST and semantic analysis remain intact.
A full-source composition case combines a module alias, annotated numeric locals
and a post-return alias with an unsigned shift assignment whose RHS writes its
target, preserving the captured left value and stored result.

Corpus 35 adds direct calls to plain top-level numeric helpers, including forward,
self and mutual calls. Thirty-nine paired full-source programs and 51 new boundary
rejections cover signatures, argument snapshots, separate invocation state, TS
metadata, finite recursion and global source budgets. No prior rejection is
promoted; all 41 reference gaps retain their original programs and diagnostics.

Corpus 36 admits Number `%` and `%=`. Sixteen rejections retain their original
IDs and source bytes as admitted pairs, including all eight selected TypeScript
remainder expressions; 24 additional pairs check ordered operand/target snapshots,
selected effects, finite loops, wrappers and direct/recursive helper composition.
The now-empty inventory remainder group is removed. The 666 remaining negatives
retain source/mode/outcome; the two admitted-operator diagnostic lists add exactly
`%` and `%=` and their copied expectations change accordingly. Other diagnostic
text, spans and frontend stages remain unchanged.

Number remainder follows [Number::remainder](https://tc39.es/ecma262/multipage/ecmascript-data-types-and-values.html#sec-numeric-types-number-remainder):
NaN/infinite dividends and zero divisors yield NaN; an infinite divisor returns the
finite dividend. Zero results keep the dividend sign. The quotient is truncated in
real arithmetic, so rounded `a - trunc(a/b)*b` is not an implementation of this rule.
An original private WAT helper reduces integer significands exactly. It is emitted
only when any emitted source function/region uses remainder, after all source
functions; source call indices and private local namespaces remain independent.
It introduces no imports, memory, source bindings or source-budget charges.
Programs without remainder retain their Wasm bytes. No new coercion or BigInt
admission follows. Repeated operations still share the existing 10,000-fuel budget.

Corpus 37 adds 29 Math.abs pairs and 35 new rejection boundaries. Only the original
`call` and `gap-math-call` programs are promoted, with their original JS source,
mode and oracle retained. The curated frontier is now 39 references. The durable
[compiled kernel test](../tests/compatibility/numeric-math-abs-kernel.test.mjs)
checks 4,109 binary64 inputs (4,096 reproducible raw patterns plus named boundaries)
against pristine Node Math.abs in both Wasm engines, using batches within the existing
CLI input limit. Negating instead of taking the magnitude fails on positive 3;
ignoring semantic binding identity wrongly admits a local Math shadow. Restored
code passes before the canonical check. All 1,500 prior JS/TS source/Wasm variants,
750 oracle sources, 664 remaining rejection diagnostics and 39 gap oracles remain
unchanged. Affine stays 93 bytes and Mandelbrot 504; fuel remains 10,000, with no
speed claim.

Corpus 38 promotes exactly 14 original TypeScript wrapped-target rejections,
preserving their TS bytes and IDs with hand-paired unannotated full JS oracles.
Another 37 pairs cover all supported compound operators, prefix/postfix snapshots,
misleading type assertions, numeric shadow bindings, helpers, finite loops and depth.
Target resolution peels one retained wrapper or inner parenthesized node at a time
and passes the original identifier to the existing symbol/const/initialization checks.
Depth starts at the containing assignment/update; every retained target wrapper or
inner parenthesis adds one, with 128 admitted and 129 rejected. Oxc discards outer
target parentheses before lowering, so those discarded nodes cannot be counted.
The original AST and semantics stay intact. No type checker, coercion, new IR or
additional write target kind is introduced. The empty wrapped-target group is removed;
all 685 other rejection observations and 39 curated references remain unchanged.

Corpus 39 adds the fixed-opcode sqrt/floor/ceil/trunc family with 49 paired
programs and 70 new boundary rejections. Only the original
`math-abs-other-method` floor source is promoted; the 39 curated references remain.
Each production-compiled kernel compares 4,147 inputs (51 named boundary/square
neighbours plus 4,096 seeded raw patterns) with original JS in both Wasm engines:
33,176 comparisons across the family. Wrong-opcode probes for all four, a signed-zero
loss probe and a semantic-shadow bypass probe fail; restored code passes. All 1,660
prior source/Wasm variants and 830 oracles remain unchanged; 684 other rejection
sources/modes/diagnostics are retained exactly, including every Math.abs diagnostic.
No import, helper, ABI, fuel or source-budget change follows from these intrinsics.

Corpus 40 promotes exactly four Boolean-complement rejections and adds 36 pairs.
Numeric `~` accepts a Boolean literal, logical negation or an admitted numeric
comparison/equality through retained parentheses and TypeScript wrappers. A pure
bounded shape scan runs before emission; assertions never establish a Boolean type.
The original operand lowers exactly once through the existing predicate path at its
original argument depth. An explicit `NumberFromPredicate` bridge converts canonical
false/true predicates to Number zero/one before the unchanged Number complement.
Ordinary Number operands retain their existing path, including `(a as boolean)`.
This follows [bitwise NOT evaluation](https://tc39.es/ecma262/multipage/ecmascript-language-expressions.html#sec-bitwise-not-operator)
and [ToNumber](https://tc39.es/ecma262/multipage/abstract-operations.html#sec-tonumber).
It does not admit general Boolean values, storage, arithmetic, calls or root logical
and conditional Boolean operands. Logical `!` retains its existing predicate domain.
All 750 other rejections and 39 curated reference observations stay unchanged.

Corpus 41 admits discarded Number/Boolean evaluation with 45 paired programs,
including 13 exact ordinary promotions, and 30 new boundary rejections. Effects,
short-circuit selection and original nesting depth survive discarded results.
All 737 retained rejection diagnostics remain exact; all 39 curated gap references
remain. This introduces no Boolean storage, call arguments, ABI results or coercion.

Corpus 42 adds 41 paired primitive-Boolean unary `+`/`-` cases and 18 explicit
boundary rejections, with no old rejection promoted. The already-whitelisted
operators reuse the unchanged Boolean-shape classifier and predicate-to-Number
bridge used by `~`; `+false` is +0 and `-false` is -0. Original operands execute
once at their original depth. Assertions never establish a Boolean runtime kind;
raw Boolean identifiers and root Boolean logical/conditional/sequence operands
remain outside this bridge. Logical `!` alone remains outside the numeric-return
contract. The post-local baseline contains 797 earlier rejection observations and
38 curated references; unary plus/minus promotes none.
The rules follow [unary plus](https://tc39.es/ecma262/multipage/ecmascript-language-expressions.html#sec-unary-plus-operator),
[unary minus](https://tc39.es/ecma262/multipage/ecmascript-language-expressions.html#sec-unary-minus-operator)
and [ToNumber](https://tc39.es/ecma262/multipage/abstract-operations.html#sec-tonumber).

The ordinary admitted tuple contains JS/TS function bodies and optionally an
independent JS oracle body. An optional sixth metadata field instead supplies
complete `sourceJS`/`sourceTS` text; its default oracle is the exact full JS source.
An explicit full `oracleSource` cannot be combined with a legacy oracle body.
Metadata is validated for the whole inventory before executing fixtures. No full
source is wrapped, trimmed or normalized. The affine files and Mandelbrot's
independent body oracle retain their existing provenance. Retained inputs and
oracles are read back and checked against their recorded source hashes.

The JSON report separates each fixture's expected admission from its observed
test outcome. A passing rejection test means a diagnostic was produced and no
artifact was created; it does not count as supported execution. Unimplemented
entries carry `executed: false` and `outcome: "not-executed"`. Every executable
entry must produce its expected variants before a completed report is written.
A failed run exits nonzero with the fixture path or ID and diagnostics; partial
artifacts remain in the run directory, without a completed success report.

Report schema 1 records the corpus version, actual reference runtime/engine
versions, host OS/architecture, locked Wasmtime version, lockfile and compiler
binary SHA-256 hashes, seed, counts, per-fixture diagnostics and source/artifact
paths. Paths are relative to the run directory, except milestone links, which
are relative to the repository root. Source and Wasm hashes identify the exact
bytes used, including file-backed fixtures. Locked dependency versions describe
build inputs; they are not runtime introspection of an arbitrary binary.

## Concrete demo

The retained `tests/compatibility/fixtures/affine.ts` is:

```ts
export function run(a: number, b: number): number {
  return (a * 2 + b) / 3;
}
```

It emits **93 bytes of portable core Wasm**, identical to the JS fixture's output.
Calling `run(4, 1)` returns `3` under both Wasmtime and Node-Wasm. This is artifact
size only; it excludes the compiler and runtime and is not a platform footprint claim.

For manual inspection, use the built `target/debug/grunkalunka`
executable (`.exe` on Windows):

```text
grunkalunka compile SOURCE.ts NEW-OUTPUT.wasm
grunkalunka wat SOURCE.ts
grunkalunka eval OUTPUT.wasm < input-bits.txt
```

The `eval` harness accepts two space-separated 16-digit hexadecimal binary64
patterns per line and emits one result pattern per line. For example, inputs
`4010000000000000 3ff0000000000000` represent `4` and `1`; the affine result is
`4008000000000000` (`3`). Hex transport preserves signed zero and non-finite values.
The host compiles and instantiates once per invocation and evaluates the whole
batch. No imports or WASI are linked. `eval` is for locally generated artifacts,
not a hardened arbitrary-module execution service.

The implementation is split into `crates/grunkalunka-compiler` (source to portable
Wasm, no Wasmtime dependency), `crates/grunkalunka-runtime` (numeric module
instantiation and execution), and `crates/grunkalunka-cli` (files, standard input
and command handling). The root Cargo workspace and lockfile are authoritative.
The two libraries take source text or Wasm bytes; filesystem access remains in the CLI.

## Experimental contract

- One runtime module-level `export function run` with two ordinary parameters,
  alongside plain unexported numeric helper declarations and the explicit type declarations described below.
  Inputs are **already primitive JS numbers**, represented as Wasm `f64` values.
  This ABI contract is independent of whether TS annotations are present.
- Helper signatures are collected before any body is lowered, so calls can precede
  declarations. A bare callee must resolve by semantic SymbolId to a collected
  function; local/parameter/TDZ shadows never fall back by spelling. Inputs on the
  numeric fast path must be Numbers; callers must supply at least the declared count. Supported
  surplus expressions execute for their effects before the call. Arguments
  execute once from left to right and retain snapshots across later argument
  writes. Each invocation has independent mutable parameters and locals. Every
  body, including unused helpers, must satisfy its checked return coverage.
  Synchronous module declarations can also be read, aliased, stored and passed to
  typed local callbacks through [module-identity adapters](managed-values.md#source-module-declaration-values).
  Direct calls retain their fast path; the managed representation can carry
  checked managed inputs/results without treating TS annotations as proofs.
  Calls through known own object/array fields use the same complete synchronous
  signatures and preserve the actual field snapshot. The conservative
  [stored-field contract](managed-values.md#calls-through-known-own-fields)
  rejects missing, mixed or opaque alternatives rather than inferring callability
  from a type annotation or one positive function origin.
  Nested declarations/captures and writes to module function bindings remain
  rejected, including writes in dead or unused code. Missing inputs, more than
  1,000 supplied arguments, spread, nonliteral defaults, rest and optional calls stay outside
  this subset. Call-site type arguments erase as unvalidated metadata; see
  [the contract](#direct-module-call-type-arguments).
  Self/mutual calls share the existing Wasmtime store's fuel budget; they do not
  renew it. The existing engine stack guard also remains in place. Neither is a
  static termination proof or a guarantee for arbitrary host-thread stacks.
- The numeric profile supplies pristine Math intrinsics. All ten methods below
  share one lookup rule. The receiver must resolve to the global Math value.
  A parameter, local, TDZ binding or module helper named Math retains its own
  semantics. Type-only names do not shadow the global value.
  Dot access, literal string keys, substitution-free templates, parentheses
  and erased TypeScript wrappers can be combined. Optional member access and
  optional calls are equivalent to ordinary calls here because the global and
  the selected method are both present. A computed key with effects cannot
  use this shortcut.
  The evaluator expands dense array literal spreads in source order, including
  nested and empty spreads. Both the source list and expanded list are bounded
  at 1,000 arguments. Unknown iterables, holes, dynamic method names and
  first-class Math references remain outside this path.
- Static reads of the eight Math constants and eight Number constants use
  binary64 literals, including the smallest positive subnormal for Number.MIN_VALUE.
  Literal keys and optional access use the same pristine global lookup as calls.
- Math.abs, Math.sqrt, Math.floor, Math.ceil, Math.trunc, Math.round,
  Math.sign, Math.fround and Math.clz32 use the existing primitive ToNumber lowering for their first
  argument. Omission produces NaN except for clz32, which returns 32.
  Surplus expressions execute left-to-right for their effects. The evaluator
  preserves the first operand across assignments and waits and applies the
  operation after the last argument. Missing inputs do not read a source
  `undefined` or `NaN` binding.
  With a supplied primitive, abs emits `f64.abs` after conversion;
  sqrt/floor/ceil/trunc emit their corresponding `f64` opcode; fround emits
  `f32.demote_f64` followed by `f64.promote_f32` for correctly rounded
  Float32 results represented as JavaScript binary64 Numbers. Conversion is pure
  for these admitted primitive kinds; effectful object conversion is not admitted.
  No integer conversion or generated arithmetic helper is added.
  Non-NaNs compare exact binary64 bits; NaNs compare by class, not payload/sign.
  Abs maps negative zero to positive zero. Round selects the nearest integer
  with ties toward positive infinity and returns negative zero for inputs
  from -0.5 through -0. It compares the distance from the floor with 0.5
  to avoid rounding the input prematurely. Sign preserves both zeros and
  NaN and returns +1 or -1 for other inputs, including infinities.
  Sqrt, floor, ceil, trunc and fround preserve input negative zero.
  Negative nonzero sqrt inputs, including negative infinity, return NaN. Call-site
  type arguments erase as described [below](#math-intrinsic-type-arguments).
  Global Math writes, property patches, reification and external realm integration
  remain open work; Math and its methods are not immutable language globals.
  See [Math.abs](https://tc39.es/ecma262/multipage/numbers-and-dates.html#sec-math.abs),
  [Math.sqrt](https://tc39.es/ecma262/multipage/numbers-and-dates.html#sec-math.sqrt),
  [Math.floor](https://tc39.es/ecma262/multipage/numbers-and-dates.html#sec-math.floor),
  [Math.ceil](https://tc39.es/ecma262/multipage/numbers-and-dates.html#sec-math.ceil),
  [Math.trunc](https://tc39.es/ecma262/multipage/numbers-and-dates.html#sec-math.trunc)
  [Math.fround](https://tc39.es/ecma262/multipage/numbers-and-dates.html#sec-math.fround)
  and [Wasm floating numerics](https://webassembly.github.io/spec/core/exec/numerics.html#op-fsqrt).
- The same pristine numeric Math profile also admits `Math.min` and
  `Math.max` with zero to 1,000 arguments. The zero-argument results are
  +Infinity and -Infinity respectively. Each argument is evaluated and
  converted from the admitted four primitive kinds in source order; the
  iterative fold retains snapshots across subsequent argument effects.
  The verified f64 binary operations emit Wasm `f64.min`/`f64.max`,
  preserving signed-zero ordering and propagating NaN; no recursive native
  lowering or host call is introduced. Missing and explicit undefined inputs
  are distinct: zero arguments return the identity, while an explicit
  Undefined argument converts to NaN. The existing primitive ToNumber
  constraints apply to every expanded argument.
- The pristine `Math.imul(first, second)` intrinsic accepts the same
  source-proven Number/Boolean/Null/Undefined arguments and returns a Number.
  The first two arguments convert via the existing ToInt32 bits lane and
  multiply with wrapping Wasm `i32.mul`; the signed i32 result converts to
  binary64 exactly. Fractional and nonfinite operands follow JavaScript
  ToInt32, so NaN, infinities and an omitted argument contribute zero.
  Additional arguments evaluate in source order but do not participate in
  the product. Calls preserve primitive operand snapshots, even if later
  surplus expressions reassign their source bindings. The 1,000-argument,
  source-depth and small-stack limits remain in force.
  See [Math.imul](https://tc39.es/ecma262/multipage/numbers-and-dates.html#sec-math.imul).
- Pristine `Math.clz32(value)` counts leading zero bits after the existing
  ToUint32/ToInt32 conversion (their bits are identical). It emits Wasm
  `i32.clz` and converts the resulting unsigned count to a binary64 Number.
  Missing, undefined, NaN, infinite and zero inputs produce 32; negative and
  overflowing finite values are reduced modulo 2³², matching JavaScript.
  Surplus arguments execute after the saved first operand. See
  [Math.clz32](https://tc39.es/ecma262/multipage/numbers-and-dates.html#sec-math.clz32).
- The body admits initialized numeric `const`/`let` declarations and
  discarded Number/Boolean expression statements in source order, lexical blocks and
  statement `if`/`else`, and `while`/`for`/`do...while` loops. Empty statements
  fall through without generating IR operations, values or source cells. They
  count once toward the statement budget and use ordinary source nesting. An
  empty body does not establish return coverage or prove termination.
  Early numeric returns are supported. Every structural path must return a number:
  a sequence must reach a guaranteed return; a block inherits that result; an `if`
  guarantees return only when both present arms do. Missing-return paths and
  runtime statements following a guaranteed return, break or continue (including
  mixed abrupt branches) are rejected, even if valid JavaScript. Recognized type
  declarations may follow them while retaining the same completion alternatives.
  Initialized lexical identifiers are evaluated left to right; each lexical binding
  becomes available only after its own initializer. Bare `let` and function-scoped
  `var` follow their dedicated initialization contracts below. References resolve
  through semantic symbol identities.
  The [managed binding and iteration path](#managed-bindings-and-iteration)
  separately admits nested object/array declarations and intrinsic-array
  `for...of` with lexical identifier or pattern heads.
  Unresolved references named exactly `Infinity` and `NaN` read their standard
  primitive numeric values. Resolved local and parameter symbols retain normal
  binding, mutation and TDZ rules, including when they shadow those names.
  These reads generate constants without host access; other global references and
  property access such as `globalThis.Infinity` or `Number.NaN` remain rejected.
  Numeric expressions admit literals, these two intrinsic reads, initialized bindings, parentheses, binary
  `+ - * / % & | ^ << >> >>>`, unary `+ - ~`, and ternaries. Numeric `~`, `&`, `|` and `^` use signed 32-bit wrapping
  semantics and yield Numbers for Number operands. Binary `&`, `|`, `^`, `<<`,
  `>>` and `>>>` also accept represented Undefined, Null and Boolean operands
  through existing primitive ToNumber lowering before the integer operations.
  Both operands run eagerly, left to right; RHS writes and waits cannot replace
  the captured left value. Bitwise results use signed conversion, including positive zero.
  Shifts also retain both converted Number operands in source order. The count is
  truncated and wrapped, then masked to five bits. `<<` shifts left and `>>`
  sign-extends; both return signed results. `>>>` zero-fills and alone uses unsigned
  result conversion, so `-1 >>> 0` returns `4294967295`. Shift results are Numbers
  and zero results are positive zero.
  Unary `+`, `-` and `~` use primitive ToNumber for represented Undefined, Null,
  Boolean and Number operands. Inline Boolean literals, negation, comparisons and
  immutable Predicate bindings retain their direct Boolean-to-Number bridge;
  other admitted primitive expressions use General conversion. Logical,
  conditional and comma operands can therefore supply primitive values. Unary plus
  copies the converted Number; unary minus uses f64 negation, so `-false` retains
  -0. Bitwise not uses existing ToInt32 and complement operations. Number operands
  keep their existing path. TS assertions are erased and do not prove runtime kinds;
  a direct Boolean return remains outside the Number result profile.
  Conditions admit Boolean literals, logical negation, numeric
  `< <= > >= == != === !==` comparisons and represented primitive truthiness. Truthiness
  evaluates its expression once; null, undefined, false, ±0 and NaN are false.
  True and other represented Numbers are true.
  Number equality operands keep their original lowering. On that domain, `==`/`!=` use
  the same comparisons as `===`/`!==`: NaN is unequal to every number and signed
  zeros compare equal. Ordered snapshots preserve operand effects. No coercion
  is introduced by equality itself. Strict `===`/`!==` also accept two proven Boolean
  operands through the bounded same-kind bridge below. The four represented kinds
  additionally admit mixed-kind strict equality through General operands; loose Boolean
  equality and Boolean relational operands remain outside admission. Results remain
  predicates, and may enter the
  explicit primitive Number bridges; direct ABI results remain Number-only.
  Comma operands execute left to right; non-final Number or Boolean results are
  evaluated and discarded. The final operand retains its surrounding Number or
  predicate contract. Expression statements and expression-form for initializers
  and updates also discard Number/Boolean results. A pure bounded syntax inspection
  selects predicate lowering only for Boolean-producing result shapes, including
  mixed logical/conditional results; Number-only trees retain their original path.
  Only the selected branch executes. Type assertions never prove runtime kinds;
  mutable storage, call arguments, assignment RHS values and returns remain Number-only.
  Binary arithmetic has the bounded inline and immutable-Predicate operand conversions described below.
  Immutable Boolean const locals have the predicate-position boundary described below.
  Numeric `&&` and `||` evaluate the left operand once and return its original
  snapshot or the selected RHS result. The RHS is fully admitted but executes only
  in the selected branch. In predicate positions `&&` and `||` may also combine
  comparisons, Boolean literals, negation and represented General truthiness. Their internal
  result is a canonical predicate, with the same evaluation order and selected
  effects. Raw Boolean/comparison operands remain rejected outside the admitted unary
  conversion in numeric value positions;
  Binary `??` uses the separate nullish-selection contract below.
  Both ternary arms must be admitted. In Number-value positions they yield numbers
  through `if (result f64)`; in predicate positions they yield predicates through
  `if (result i32)`, converting only the selected arm to truthiness at runtime.
  TS parameter, return and local type annotations are unvalidated metadata.
  Unknown names, type queries, compound types and declarations contradicting the
  numeric body are accepted without assignability checking. They do not convert
  runtime values or prove numeric admission. The original Oxc AST and arena retain
  this syntax through compilation; the resulting artifact contains only WAT/Wasm,
  without persistent declared-type metadata. The numeric IR types come from the
  ABI and validated runtime operations, independently of annotation spelling.
  TypeScript `as`, angle-bracket assertions, postfix non-null `!`, and `satisfies`
  are erased in expression and predicate positions. Each wrapper counts toward
  nesting, and its runtime operand must independently satisfy admission. Wrapped
  comparisons stay predicates. No type checking or runtime conversion follows
  from a wrapper's asserted type. Generic runtime functions remain unsupported.
  Explicit type aliases/interfaces are admitted wherever Oxc parses them as
  statements, with either declare flag. Direct named exports wrapping exactly
  those declarations and default interface exports are also admitted. Each whole
  declaration, including its export wrapper, charges one source statement and
  retains ordinary statement depth checks. Type members emit no operations and
  consume no runtime locals or expression depth. Module admission selects one
  exported entry and any plain unexported helpers;
  declaration-level `import type`/`export type` items also erase and charge one
  statement each. Runtime imports, inline type specifiers, runtime export/re-export
  lists beyond the local entry export, ambient values, enums, namespaces and module/global augmentations remain
  unsupported. Type names do not create numeric bindings. See
  [type-only module items](#type-only-module-items).
  Binary `**` accepts the literal exponents -1, 0, 1 and 2 for represented
  numeric operands. The corresponding `**=` form supports writable locals
  and admitted own data properties, evaluating the target reference once.
  Exponentiation evaluates and converts the base once, including when
  the exponent is zero. Other exponents retain an explicit diagnostic.
  Pure numeric parameter defaults use the same powers on numeric constants
  and on earlier parameters with represented primitive inputs. Only an
  omitted or Undefined argument selects the default.
  `=`, `+=`, `-=`, `*=`, `/=`, `%=`, `&=`, `|=`, `^=`, `<<=`, `>>=` and `>>>=`
  expressions write to an initialized parameter or
  `let` binding and return the assigned number. Compound operations snapshot the
  target before evaluating the RHS once, apply the corresponding numeric Binary
  operation, then store and yield the computed result. Arithmetic and bitwise/shift
  compounds accept represented Undefined, Null, Boolean and Number operands;
  General target cells receive a packed Number result. Plain assignment keeps its
  separate source contract. `>>>=` retains unsigned Number results. Prefix/postfix
  `++` and `--` store the updated
  number and return the new/old snapshot respectively. The RHS runs once; a typed
  IR value and separate
  Wasm temporary preserve its snapshot across the store. Numeric expression
  statements evaluate their full expression and discard its Number result. This
  includes writes, arithmetic, comma expressions, numeric short-circuit and ternary
  expressions, parentheses and runtime-transparent TypeScript wrappers. Writes to `const`, globals,
  self/forward locals and property/destructuring targets are rejected.
  TypeScript `as`, angle assertions, non-null and `satisfies` wrappers may surround
  numeric assignment/update targets; their original identifier references retain
  semantic binding identity. Types do not coerce or validate the Number operand.
  Scope exit removes bindings from visibility without recycling their physical
  Wasm slots. Both branches are admitted independently before encoding. Explicit
  Wasm returns preserve completion; a final `unreachable` is a validator aid only
  after the structural return check succeeds. Each `while` is treated as possibly
  falling through, even when its body returns. A following numeric return is required
  on that path. Loop-body locals are initialized on each entry and disappear from
  visibility on exit; physical slots are not reused for sibling declarations.
  Numeric `for` initializers may be omitted, an initialized `let`/`const` binding
  list, or an admitted discarded Number/Boolean expression. Tests use the admitted predicate forms, or may be omitted for an
  unconditional test; updates are discarded Number/Boolean expressions or omitted. Initialization
  runs once, then each iteration tests, executes the body, and executes the update.
  A return or break skips the update, but the compiler still admits the whole source body
  and update independently. Header bindings are visible only inside the loop;
  body locals are invisible to the update. `for` remains possibly falling through
  for structural return checking, including with an omitted test. The supported
  numeric subset cannot observe per-iteration environment identity because captures
  and `eval` remain unsupported.
  Numeric `do...while` executes its body before every test, including the first.
  Body locals are invisible to the condition and initialize on each body entry.
  A return or break skips the test at runtime; the entire test must still satisfy admission.
  A `do` guarantees a numeric return exactly when its body does, so a guaranteed
  returning body needs no fallback and any following statement is rejected.
  Unlabelled `break` exits the nearest enclosing while/for/do loop, including
  through nested blocks and branches. It never supplies a numeric return; mixed
  break/return paths remain distinct until the loop consumes its own breaks.
  Unlabelled `continue` ends the nearest loop body, reaching the while test,
  the for update then test, or the do test. Nested loops restore both outer targets.
  Continue is distinct from normal completion and return until its loop consumes it;
  a do body with both return and continue paths still needs a following return.
  Explicit condition/yield regions and for updates must complete normally, and
  source for initializers remain numeric. Each source break or continue counts
  once as a statement, while generated exit/body-end blocks do not consume source
  budgets. The emitter's additional loop blocks may change
  artifact bytes and fuel cost; the 10,000-fuel allowance is unchanged.
- Oxc-recognized directive prologues at module/function entry are admitted.
  These initial string-literal expression statements are evaluated normally in
  ECMAScript; their completion values are unobserved by this explicit-number-return
  ABI, so no runtime values or IR are emitted. Module code and its contained
  function are already strict. Unknown directives have ordinary ECMAScript literal
  semantics; no framework or implementation-specific directive meaning is defined.
  Each module/function directive counts once in the shared statement budget,
  including before the numeric body, without consuming locals or nesting depth.
  Parser and semantic diagnostics remain authoritative. Parenthesized
  and later module strings also work as independent discarded literals.
  The admission follows [Directive Prologues and strict module code](https://tc39.es/ecma262/multipage/ecmascript-language-source-code.html#sec-directive-prologues-and-the-use-strict-directive).
- The public `run` entry can also be a locally declared function exported
  with `export {run}` or `export {localName as run}`. The declaration may
  precede or follow the export. Calls inside the module use the local binding.
  The separate export statement counts once in the source statement budget.
- Discarded literal expressions, empty statements, `debugger;` and erased
  type declarations may follow an
  unconditional return, throw, break or continue. They still count toward
  source limits. Unreachable pure Number expressions and returns are validated
  without emission; this includes numeric literals, initialized Number reads and
  unary/binary numeric operations. Plain assignments of such a value to a mutable
  Number binding are also checked and discarded. Calls, updates, predicates,
  unresolved reads and other executable tails retain their own diagnostic. A
  unreachable `const` or initialized `let` Number declaration list may feed
  later validated Number expressions in the same suffix. Sequential declarators
  see earlier bindings, and writes require `let`; every binding still consumes
  the source-local budget.
- Standalone module literals (including untagged templates without
  substitutions) and `void` of such literals may surround the entry. Each
  expression statement counts against the statement budget. Parentheses,
  erased type wrappers and `void` count toward the expression depth limit.
- Module-level empty statements and local empty exports (`export {};`) may
  surround the entry and helpers. Each counts once in the shared statement
  budget. An empty re-export with a module source still requests that module.
- An initial Oxc-recognized hashbang is an ordinary discarded comment. The
  original source is parsed once: no BOM stripping, trimming or hashbang removal
  occurs. A BOM, whitespace or another comment before `#!` remains a syntax error;
  a BOM after the hashbang's line terminator is ordinary whitespace. LF, CR, LS
  and PS terminate the comment, including CRLF. No terminator means the comment
  extends to EOF, so an export on that same line is not an entry declaration.
  Hashbangs emit no IR and consume no statements, locals or nesting depth, while
  every original UTF-8 byte still counts toward the 16 KiB limit. The entry and
  whole-body admission rules remain unchanged. See [Hashbang Comments](https://tc39.es/ecma262/multipage/ecmascript-language-lexical-grammar.html#sec-hashbang-comments).
- The original numeric-only admission excludes extra runtime statements/exports/imports,
  parameter defaults/rest/destructuring, async/generator/declare functions,
  runtime `this` values, modifiers, indirect/property/optional calls except the specified numeric Math intrinsics, strings/objects/BigInts,
  other declaration forms, uninitialized locals, `**=`/`??=` assignments,
  `for-in` and labels. [Returning switch dispatch](returning-switch.md) now admits
  grouped labels, fallthrough, break and proven represented operands with an optional default;
  shared-case lexical bindings remain guarded. The separately documented managed, primitive
  and async extensions have their own admission; in particular,
  [managed bindings and iteration](#managed-bindings-and-iteration) admit the
  supported object/array declarations and intrinsic-array `for...of` forms.
  Boolean arithmetic outside the explicit operand bridges, Boolean returns and
  self/forward local references are outside the numeric-only admission, even in
  unselected branches. These restrictions do not determine the validity of
  arbitrary JavaScript.
- Admission covers the entire AST, including directives/modifiers stored outside
  ordinary statements; directives and explicit type declarations still charge
  their source statements. Oxc parser and semantic syntax diagnostics are checked.
  The compiler does not run a TypeScript type checker or infer arbitrary JS types.
- AST grouping is preserved; there is no optimizer, reassociation, constant folding
  or fused multiply-add lowering. Literal values use Oxc's binary64 parse followed
  by round-trippable WAT decimal spelling (explicit `inf` for overflow literals).
- Source limit 16 KiB; expression nesting limit 128; at most 128 source locals
  across all functions and lexical scopes and 256 recursively counted statements, including
  module/function directives, explicit type declarations, block/`if`/`while`/`for`/`for-of`/`do`
  nodes, both arms, loop bodies and returns. Each added helper declaration charges
  once; the historical entry wrapper remains uncharged. Helper parameters are
  separate from the declared-local budget and limited to 1,000 per function by the
  backend resource bound. A `for` header
  declaration counts once as a statement, with one local per bound identifier. Header
  expressions use the ordinary expression nesting budget. Statement nesting limit 64;
  generated IR values, regions and Wasm temporaries do not consume source budgets;
  host input batches at most 4096
  pairs and 10,000 fuel per call. Each harness subprocess has a timeout; the whole
  compatibility replay uses the [inventory-derived watchdog](testing.md), with a
  three-minute floor, ten-minute cap and one-minute outer subprocess margin. These
  are engineering experiment bounds, not measured performance or platform policy.
- Compile finishes parsing/admission/encoding in memory before opening a fresh
  output file. Existing destinations are refused. Expected compile rejection must
  leave its previously nonexistent destination absent.

Calling a raw generated export with a string, missing argument or object is outside
the ABI: JS WebAssembly bindings can perform their own conversions. A future
application boundary must specify/guard its supported argument semantics. A TS
`number` annotation is not used to justify accepting those calls or erasing coercions.

## Observations — 2026-10-23

Environment: Windows `x86_64-pc-windows-msvc`; rustc/Cargo 1.99.1; Node v20.10.0;
Oxc 0.155.0; Wasmtime 50.0.0 with Cranelift/runtime/std/anyhow features, defaults off;
wat 1.262.0. Cargo lockfile pins transitives. Dev build, Rust debug info disabled in
this development build; neither compiler nor runtime was release-benchmarked.

The corpus-43 replay reports:

```text
PASS 2796420 numeric comparisons; 839 rejected inputs; overwrite preserved
DEMO: affine.ts -> Wasm; run(4, 1) = 3
PASS all checks (Node v20.10.0)
```

1115 programs, each written as JS and TS, produce 2230 modules.
Each module is validated and run in Wasmtime and Node-Wasm over 627 argument pairs: the Cartesian
product of 19 named boundary values plus 256 reproducible raw-bit pairs from seed
`4752554e`, plus ten named Mandelbrot orbit pairs. This yields 2,796,420 engine-to-JS
comparisons. The explicit demo calls in both engines are additional assertions. All JS/TS module pairs emit identical bytes.

The [TypeScript erasure fixtures](../tests/compatibility/typescript-erasure.mjs)
use hand-paired JavaScript references. They check all four wrappers around numbers
and comparisons, nested forms, ordered writes, snapshots, loop-condition effects,
NaN/±0 behavior and the 128-node nesting boundary. Unsupported calls, strings and objects remain
rejected inside wrappers, including unselected arms. Const writes, uninitialized
bindings and depth 129 also remain rejected. Wrapped writes now have separate
hand-paired [target fixtures](../tests/compatibility/numeric-ts-write-targets.mjs).
This follows TypeScript's runtime treatment of
[assertions and non-null expressions](https://www.typescriptlang.org/docs/handbook/2/everyday-types.html#type-assertions)
and the type-only role of [`satisfies`](https://www.typescriptlang.org/docs/handbook/release-notes/typescript-4-9.html#the-satisfies-operator),
without claiming upstream type checking or general TypeScript compatibility.

The [numeric for fixtures](../tests/compatibility/numeric-for.mjs) use finite,
input-independent counters or bounded returns. They test header omissions,
initializer-once and terminal-test effects, update ordering, return skipping the
update, nested shadows and body-local initialization. A composed header combines a
numeric logical condition with comma/update effects in the step. Exact source limits include
the header declaration charge and exclude generated regions. A finite mutation
moving the step before the body changes a result from 12 to 123 and is detected.
The admitted order follows [ForBodyEvaluation](https://tc39.es/ecma262/multipage/ecmascript-language-statements-and-declarations.html#sec-forbodyevaluation);
captures and observable per-iteration environment identity remain outside admission.

The [numeric do fixtures](../tests/compatibility/numeric-do.mjs) check at-least-once
execution with zero, signed zero and NaN tests, repeated condition effects, per-entry
initialization, nested scopes and early returns. Guaranteed returning bodies need
no fallback, while unsupported conditions are rejected even after such returns.
A finite `false` condition composes with the admitted Boolean-literal predicates.
Exact statement/local/depth limits remain source-based. A finite mutation treating
the loop as a pretest loop changes a result from 5 to 2 and is detected. The order follows
[DoWhileLoopEvaluation](https://tc39.es/ecma262/multipage/ecmascript-language-statements-and-declarations.html#sec-runtime-semantics-dowhileloopevaluation).

The [numeric equality fixtures](../tests/compatibility/numeric-equality.mjs) check
both operators over all boundary and raw-bit vectors, ordered operand mutations,
TS wrappers, comma and negated predicates, and finite loop tests. This Number-only mapping
follows the same-type branch of
[IsLooselyEqual](https://tc39.es/ecma262/multipage/abstract-operations.html#sec-islooselyequal)
and [Number::equal](https://tc39.es/ecma262/multipage/ecmascript-data-types-and-values.html#sec-numeric-types-number-equal).
The retained coercive reference still rejects its string operand; only its
expected diagnostic changes from an unsupported operator to an unsupported expression.
A focused mapping-swap mutation changes an equality branch result from -0 to +0
and is detected; the original mapping is restored before the full replay.

The [numeric statement fixtures](../tests/compatibility/numeric-statements.mjs)
check discarded literals, reads, arithmetic, ordered mutation, selected branches,
blocks, finite loop bodies, all four whole TypeScript wrappers and source budgets.
An asserted type does not convert a runtime value or justify numeric admission.
The admitted behavior follows expression evaluation and value retrieval in
[ExpressionStatement evaluation](https://tc39.es/ecma262/multipage/ecmascript-language-statements-and-declarations.html#sec-expression-statement-runtime-semantics-evaluation);
completion values cannot cross this experiment's explicit numeric return ABI.
A finite mutation skipping statement lowering changes a returned result from 3
to 2 and is detected; the full replay runs after exact restoration.

The [empty statement fixtures](../tests/compatibility/empty-statements.mjs) check
standalone/nested empties, branches and finite loop bodies with input-independent
counters. Exactly 255 empty statements followed by a return fit the 256-statement
budget; one more empty is rejected. A mutation skipping empty-statement charges
wrongly admits the latter program and is detected. Sixty-four nested `if(false)`
statements with an empty body fit the nesting bound; 65 do not. Missing returns,
statements after a guaranteed return, a module-level prefix and bare `return;`
remain rejected. This follows
[EmptyStatement evaluation](https://tc39.es/ecma262/multipage/ecmascript-language-statements-and-declarations.html#sec-empty-statement-runtime-semantics-evaluation).

The [numeric complement fixtures](../tests/compatibility/numeric-bit-not.mjs)
check truncation, wrapping, nonfinite inputs, nested complements, update snapshots,
TypeScript wrappers, predicates, finite loops and source budgets. Complement follows
[Number::bitwiseNOT](https://tc39.es/ecma262/multipage/ecmascript-data-types-and-values.html#sec-numeric-types-number-bitwiseNOT)
and [ToInt32](https://tc39.es/ecma262/multipage/abstract-operations.html#sec-toint32).
The emitter reduces a captured value modulo `2^32`, converts without trapping to
`i64`, wraps to `i32`, complements, then converts the signed result to `f64`.
It reads the captured snapshot twice without repeating source evaluation. A
separate emitted-Wasm probe checks 4,265 inputs in both engines, including raw
bits and neighbors around `2^31`, `2^32`, `2^53` and `2^84`. Finite mutations
flooring the initial value or saturating directly to `i32` are detected and restored.

The [binary bitwise fixtures](../tests/compatibility/numeric-bitwise-binary.mjs)
check all three operations over the full vectors, operand snapshots, eager RHS
effects, nested complements, TypeScript wrappers, finite loops and source limits.
They follow [NumberBitwiseOp](https://tc39.es/ecma262/multipage/ecmascript-data-types-and-values.html#sec-numberbitwiseop)
and [ordered binary evaluation](https://tc39.es/ecma262/multipage/ecmascript-language-expressions.html#sec-evaluatestringornumericbinaryexpression).
Both captured values use the unchanged complement conversion helper before
`i32.and`, `i32.or` or `i32.xor`, then signed conversion returns a Number. An
additional emitted-Wasm probe checks 5,110 input pairs in both engines, covering
raw bits, fractions, wrapping boundaries and nonfinite inputs on either side.
Finite mutations mapping AND to OR or evaluating the RHS before capturing the
left operand change expected results from 1 to 7 or 3 and are detected.

The [numeric shift fixtures](../tests/compatibility/numeric-shifts.mjs) check all
three shifts, count masking, signed and unsigned results, eager operand effects,
wrappers, finite loops and source budgets. They follow the Number
[shift operations](https://tc39.es/ecma262/multipage/ecmascript-data-types-and-values.html#sec-numeric-types-number-leftShift).
The unchanged helper supplies both captured bit patterns; Wasm's `i32.shl`,
`i32.shr_s` and `i32.shr_u` mask counts modulo 32. Only `>>>` uses
`f64.convert_i32_u`; the other integer operations retain signed conversion.
Both engines check an additional 9,504 edge/raw input pairs and three specified
fixed results. Finite mutations using zero-fill for `>>` or signed conversion for
`>>>` are detected and restored before replay.

The [bitwise/shift compound fixtures](../tests/compatibility/numeric-bitwise-compounds.mjs)
exercise all six mappings through the existing assignment path, following
[compound assignment evaluation](https://tc39.es/ecma262/multipage/ecmascript-language-expressions.html#sec-assignment-operators-runtime-semantics-evaluation).
They separately observe the stored value, yielded snapshot and RHS count,
including writes to the target during RHS evaluation. A finite `&=`-to-OR mapping
mutation changes a stored/yielded result from 11 to 77 and is detected; the original
mapping is restored before the canonical replay. No conversion, IR or emitter
change is needed.

The [direct-call fixtures](../tests/compatibility/numeric-calls.mjs) use complete
JS/TS modules and exact full-source JS oracles. Recursion counters and loops are
finite independently of the 627 input pairs. The 1,000-parameter case is validated
and executed in both engines; 1,001 parameters reject before emission. A finite
argument-order mutation changes a stored result from 533 to 353 and is detected.
A separate Wasmtime-only finite-depth recursion test observed `OutOfFuel`, then
successfully reused the same instance. It does not claim that `StackOverflow` was
observed, and is never executed in a JS oracle. Adding calls leaves all 1,342 prior
JS/TS source and Wasm variants byte-identical, including affine at 93 bytes and
Mandelbrot at 504 bytes. The fuel allowance remains 10,000; no speed claim follows.

The expressions cover basic operators, nested unary operators, signed-zero and
smallest-subnormal literals, overflow literals, integer literals rounded beyond
`2^53`, nondecimal literals, grouping/cancellation and separate rounding. Input
vectors include ±0, subnormals, extremes, infinities and NaN. Non-NaN results compare
exactly (including signed zero); NaNs compare by class, not payload or sign.

The added programs cover every comparison, NaN predicates, signed-zero branches,
nested conditions, chained locals, Unicode identifiers and local/function-name
shadowing. The original L0 run had 39,488 comparisons and 48 rejections.

Mutation fixtures observe assignment values and later reads, chained assignments,
statement/operand evaluation order, effects during initialization and comparisons,
selected-branch effects and signed zero. A boundary fixture uses 128 locals and
256 statements. Removing the emitted assignment state update leaves valid Wasm
but causes the corpus to fail on an observed result mismatch. This demonstrates
sensitivity to lost writes; it is not exhaustive mutation testing.
Simple identifier targets have no observable target-evaluation effects here;
general property-target assignment behavior remains untested.

Block/branch fixtures cover same-named sibling locals, outer mutation, parameter
shadowing, initialization boundaries, dangling `else`, both-arm return and one-arm
early return followed by a fallback. Negative fixtures cover scope leaks, branch
fallthrough, unreachable extra statements and recursive limits. Replacing a nested
early return with `drop` still validates as Wasm but returns the fallback value;
the behavioral comparison detects it. Loop fixtures are finite independently of
input values and test zero iterations, nested loops, body initialization, final
condition effects and early return. Omitting the loop backedge emits valid Wasm
but fails the differential result check. A separate Rust runtime test deliberately
exhausts fuel, checks `Trap::OutOfFuel`, then successfully reuses the same instance.
It never executes the infinite fixture in JavaScript or Node-Wasm. Fuel bounds
apply to Wasmtime execution; this is not a static termination proof or a universal
execution bound across engines. The affine artifact grew from 61 to 63 bytes
when explicit return/completion handling was added.

The numeric region emitter materializes ordered computations and source reads in
separate typed Wasm locals. The affine artifact consequently grows from 63 to 93
bytes (+30 bytes); the retained Mandelbrot orbit grows from 273 to 490 bytes
(+217 bytes). Both retain their results under the unchanged 10,000-fuel allowance.
These measurements describe artifact growth, with no execution-speed claim.

The continue emitter adds a generated body-end block per loop. The affine artifact
stays at 93 bytes; the retained Mandelbrot orbit now measures 504 bytes, up 14 bytes
from 490. The full corpus uses the same 10,000-fuel allowance. Finite mutation probes
detect skipping the for update (40 instead of 43) and skipping the do test (31
instead of 11). Neither probe requires an unbounded loop in JavaScript or Node-Wasm.

Adding numeric `~` leaves the non-complement affine and Mandelbrot artifacts
byte-identical at 93 and 504 bytes respectively. Complement expressions add an
inline conversion sequence; no execution-speed claim follows. The full corpus
retains the 10,000-fuel allowance.

Adding binary `&`, `|` and `^` also leaves all 1,018 previous JS/TS artifacts
byte-identical, including affine at 93 bytes and Mandelbrot at 504 bytes. The new
operators add two inline operand conversions and keep the same fuel allowance.

Adding Number shifts leaves all 1,078 previous JS/TS artifacts byte-identical,
including affine at 93 bytes and Mandelbrot at 504 bytes. No helper function,
import or new IR type is added, and the fuel allowance remains 10,000.

Adding bitwise/shift compound mappings leaves all 1,192 previous JS/TS artifacts
byte-identical. Affine remains 93 bytes, Mandelbrot 504 bytes and fuel 10,000.

The [binding-list fixtures](../tests/compatibility/multiple-declarators.mjs) compare
left-to-right initializer effects, earlier-binding reads and lexical scope.
A finite mutation that reversed declarator order changed an independent-effects
result from 14 to 13 and was detected; restoring source order restored the checks.
Each initializer is checked before publishing its own binding, preserving
self/forward-reference rejection even when a later binding shadows an outer one.
The admission follows [BindingEvaluation](https://tc39.es/ecma262/multipage/ecmascript-language-statements-and-declarations.html#sec-let-and-const-declarations-runtime-semantics-bindingevaluation).

839 malformed or unsupported programs fail explicitly, each with a unique
absent artifact destination. A separate sentinel verifies refusal to overwrite an
existing file. A mismatch reports the seed, fixture, vector and input/result bits.
Formatting, Clippy with warnings denied, both earlier frontend checks, and resolved
dependency-license screening pass. The first Clippy run reported a collapsible
conditional; it was simplified and all affected checks rerun without suppression.

Dependency metadata: 192 packages in the workspace graph, 193 distinct versions
including the retained frontend research graph, with permissible selected alternatives and no selected GPL/LGPL license.
See [license screening](dependencies.md) for scope, alternatives and limitations.

## What this tells us

**Observed:** lowering parsed syntax through verified numeric regions to Wasm
preserves results for this admitted numeric ABI and corpus under two Wasm engines.
Unsupported code fails instead of silently
changing behavior. This is stronger evidence than a hand-written Wasm demo because
the emitted instructions originate from the parsed JS/TS expressions.

**Inference:** continuing with a custom lowering experiment is practical. The
internal numeric region IR now exists and has a verifier; its limited source
contract does not settle a stable full-language IR or frontend architecture.

The numeric ABI exercises local mutation and its observable evaluation order. It
does not establish behavior for external effects, coercion of objects/strings,
functions, closures, exceptions, promises or modules.

SHORTCUT: core Wasm and a tiny typed host — sufficient for arithmetic code generation;
does not test WIT/Component Model interfaces or capability resource semantics.

SHORTCUT: WAT as an inspectable encoding step — exposes the exact generated
instructions without committing to a production emitter or optimizer.

The next frontend question is the tsrs type-query/source-identity experiment. The
separate [WIT capability host experiment](capabilities.md) now exercises resource
profiles and lifecycle checks. Neither is a hidden
prerequisite for the numeric ABI test, and neither was implemented here.

## Immutable Boolean predicate locals

`const` initializers may be Boolean literals, logical negation, admitted numeric
comparisons/equalities, or initialized immutable Boolean aliases, through retained
parentheses and TypeScript expression wrappers. Runtime initializer shape determines
the fixed `Predicate` slot type; type annotations/assertions do not coerce values.
The binding becomes visible only after its initializer succeeds. Symbol identity,
TDZ, lexical scope and once-only initializer effects remain authoritative.

Reads are admitted in existing predicate positions, including conditions, logical
negation and predicate logical/conditional operands. Unary `+`, `-` and `~` also
read initialized immutable Predicate bindings through the separate unary bridge
below. Binary arithmetic also uses that binding eligibility as described below. Mutable Boolean
locals and other Number positions (including returns and call arguments), root logical/conditional
initializer joins and discarded `flag && (a=b)` remain outside this bounded unit.
Bare/wrapped immutable Predicate reads in discarded contexts are covered below.
All source locals share the unchanged cumulative 128 limit across functions/scopes;
its diagnostic now says “source locals” for both Number and Predicate cells.

Corpus 42 adds 44 pairs, including four original promotions, and 34 boundary
rejections. Only `gap-boolean-value` leaves the curated frontier: its original
source, independent oracle, values/L4 metadata, empty prerequisites, inputs `[4,2]`
and positive-zero result are retained. The other three IDs are
`boolean-literal-local`, `not-local` and `equality-numeric-local`.
Two retained return diagnostics advance to an explicit Boolean-in-Number rejection;
exactly 13 existing local-budget diagnostics change “numeric” to “source”.
That predicate-local run recorded 1008 pairs, 2016 modules, 2,528,064 engine-to-JS comparisons,
797 rejections, 38 curated references and 56 inventory groups: 26 invalid sources,
99 resource restrictions and 672 open requirements. The Boolean-values group retains
90 records. Existing Number source/WAT/Wasm artifacts remain unchanged.

## Inline Boolean arithmetic operands

Binary `+`, `-`, `*`, `/` and `%` accept inline Boolean-producing operand shapes:
Boolean literals, logical negation and admitted numeric comparisons/equalities,
through retained parentheses and TypeScript wrappers. An arithmetic-only lowering
helper evaluates each recognized predicate once and uses `NumberFromPredicate`
to obtain false/true as +0/1. Left evaluation and its captured result finish before
right evaluation. Primitive conversion has no object hooks; ordinary Number
operands keep their original lowering and artifact bytes.

This leaves equality/comparison, bitwise/shift and compound operand dispatch
unchanged. Initialized immutable Predicate bindings now also enter the five arithmetic
operators through the bounded binding bridge below; other bare-binding binary positions remain rejected;
`!flag` may use existing predicate-position reads. Root Boolean logical/conditional
or comma-result operands are not inferred as Boolean shapes, while ordinary Number
sequence/conditional/logical expressions continue to compose. Strings, objects,
BigInts and general coercion remain outside this profile. Remainder still uses its
existing private helper, including in nested regions, and preserves signed zero.

Corpus 43 adds 66 pairs (six exact ordinary promotions) and 30 classified negatives.
Three former Rust-only rejection bodies are retained as positive assertions and
execution witnesses. No curated reference is transferred: all 38 remain. That run
recorded 1115 pairs, 2230 modules, 2,796,420 comparisons and 839 rejections in 56
groups (26 invalid, 109 resource restrictions, 704 open); 102 Boolean frontiers remain.

## Unary reads of immutable Predicate bindings

Unary `+`, `-` and `~` recognize initialized immutable Predicate const bindings,
including through retained TypeScript and parenthesis wrappers. Eligibility uses
the original reference's semantic SymbolId, published binding and fixed slot kind;
annotation spelling does not prove a runtime Boolean. The original operand is
lowered once as a predicate and the existing `NumberFromPredicate` conversion
feeds the unchanged Number unary operation. Wrappers retain original depth.

The free Boolean-shape classifier, initializer, discarded value and numeric-identifier
admission remain unchanged by that unary step. The later arithmetic bridge below
extends only five binary operand callers; the later discard selector admits only
leaf reads in discarded contexts. A bare `flag` still cannot be returned, passed,
assigned or used in bitwise/shift/compound positions; strict same-kind equality
is covered below. Mutable Boolean storage and root Boolean joins remain
outside admission. The resulting Number may compose through existing numeric paths.

Corpus 44 adds 43 pairs and 25 source-bound negatives. Exactly three ordinary IDs
move: `const-boolean-complement`, `const-boolean-plus` and
`boolean-numeric-unary-reject-identifier`; the latter two deliberately retain the
same original JS source under distinct IDs. No curated reference transfers.
Three former Rust guard spellings are positive assertions, with the additional
`const x=true; return ~x;` body retained as an execution witness. The existing
1115 admitted pairs and 836 other rejection observations remain the baseline.

## Arithmetic reads of immutable Predicate bindings

The existing bounded eligibility method is shared by unary operands and only the
five binary arithmetic operators `+`, `-`, `*`, `/` and `%`. Its body is unchanged:
original SymbolId, initialized immutable binding, fixed Predicate slot, and original
wrapper depth supply evidence. Original operands lower once to predicates and then
NumberFromPredicate; the left result is captured before the right is evaluated.
Number fallback, the binary dispatcher and the free Boolean classifier are unchanged.

That arithmetic step did not extend bitwise/shift/equality/compound operands, Boolean returns or
arguments, mutable storage or root Boolean joins. Discarded binding reads are
covered by the separate leaf-only selector below. The
native frontend liveness incident on the deferred bitwise candidate is not repaired
or retried here: the retained exact 554-byte Number depth rejection and all other
retained nesting rejections are checked before expanded focus; any native failure
stops this independent unit.

Corpus 45 adds 88 pairs and 27 classified negatives. Exactly four ordinary IDs move:
`const-boolean-arithmetic`, `boolean-arithmetic-bare-const`,
`unary-predicate-binding-reject-arithmetic` and `boolean-arithmetic-bare-const-right`.
The first three retain the same original JS bytes under distinct IDs. Two former
Rust guards transfer verbatim into positive assertions. No curated reference moves.
That arithmetic step recorded 1246 pairs, 884 rejections and 38 curated references; all 1158
prior pairs and 857 other rejection observations remain the baseline.

## Discarded immutable Predicate binding reads

Expression statements, comma prefixes and expression-form for initializers/updates
now admit bare/wrapped initialized immutable Predicate identifiers. The free
`discarded_boolean_shape` check runs first; only when false does the unchanged
`operand_boolean_shape` leaf check run. Both bodies and all result-join rules are
unchanged. The original operand lowers once through `predicate` to an unused Load;
there is no Number conversion, initializer replay or new storage/value position.
SymbolId, publication, immutable slot kind, original wrappers/depth and lexical
visibility remain authoritative. Ordinary Number and previously admitted inline
Boolean discard paths remain byte-identical.

This does not newly classify root logical/conditional/sequence results as Boolean.
For example `flag&&(a=b)` still rejects; new comma-prefix reads may naturally
compose inside otherwise admitted Number trees. Boolean returns/arguments, mutable
storage, assignment results and other excluded operator operands stay separate.

Corpus 46 adds 53 pairs and 26 classified negatives. Exactly five ordinary IDs
move: `const-boolean-statement`, `unary-predicate-binding-reject-discard`,
`arithmetic-predicate-binding-reject-discard`, `const-boolean-comma-prefix` and
`const-boolean-for-update`. The first three preserve the same original JS source
under distinct IDs. One former Rust guard transfers verbatim positive. No curated
reference moves; all 38 remain. That discarded step recorded 1299 pairs, 905 rejections and 56
groups (26 invalid, 127 resource, 752 open requirements).

## Strict same-kind Boolean equality

Predicate-position `===` and `!==` accept two operands recognized by the unchanged
bounded operand eligibility method: selected inline Boolean-producing syntax or
initialized immutable Predicate bindings, through original TS/parenthesis wrappers.
Both operands must qualify. Original SymbolId, publication and fixed slot kind
supply binding evidence; annotations never establish a runtime kind.

The left original operand lowers once as a predicate and converts through existing
`NumberFromPredicate` before the right does the same. Existing Number Compare and
`f64.eq/ne` compare the captured canonical zero/one values. The original two Number
descents remain the fallback. No classifier, binary dispatcher, IR, emitter, ABI,
runtime, source budget or native stack setting changes.

Mixed Boolean/Number operands, loose Boolean equality, Boolean relational operands,
mutable storage, root logical/conditional/comma operands and direct Boolean returns
remain outside this bridge. A valid predicate result may compose through existing
unary/arithmetic bridges and immutable initializers; no general kind policy follows.

Corpus 47 adds 47 pairs and 21 classified negatives. Exactly two ordinary sources
move unchanged: `boolean-equality-operands` and `not-equality-operand`, both JS strict
Modules. No curated reference or Rust-only negative body transfers. That step recorded
1346 pairs, 924 rejections and 38 curated references; all 1299 prior pairs and
903 other rejection observations remain the baseline.

## Numeric logical assignment

This records the original Number-only step; [General logical assignment](#general-logical-assignment)
below extends the represented value domain while retaining these scalar paths.

Initialized mutable Number parameters and `let` identifiers admit `&&=` and `||=`.
The original target is validated and loaded once before RHS effects. Number
truthiness selects the RHS for `&&=` on truthy values and `||=` on falsy values;
`0`, `-0` and NaN are falsy. The selected RHS must be an admitted Number expression.
It runs once, stores inside the selected child region and yields its captured
result. The skipped child performs no RHS evaluation or Store and yields the
original captured Number, preserving signed zero and NaN class. A later sibling
write cannot change the assignment result snapshot. The complete RHS must satisfy
source admission even when runtime selection skips it.

Original target SymbolId resolution, wrapper depth, initialization/publication and
const restrictions remain. Even valid JavaScript const writes that would short
circuit stay outside this admission profile; they are not classified as invalid
syntax. `??=`, `**=`, property/global/uninitialized targets, general values and bare
Boolean RHS results remain outside admission. Explicit existing numeric bridges
may supply Number RHS values. No classifier, IR/backend/runtime, ABI, dependency
or source budget changes.

Corpus 48 contributes 64 paired programs (including two exact ordinary promotions)
and 28 classified negatives. `unsupported-compound-8` and `unsupported-compound-9`
retain their original JS strict Module sources; no curated reference or Rust-only
guard transfers. The two retained `**=`/`??=` observations change only their honest
operator-whitelist text. The logical-assignment group remains open with an explicit
Number-only assessment. That step recorded 1410 pairs, 950 rejections and 38 curated
references; 922 old rejection observations remain, with those two exact diagnostic
text exceptions. This is bounded source support, not a general assignment policy.

## Type-only module items

Declaration-level TypeScript `import type` and `export type` items erase after the
original Module parse and Semantic pass. Import declarations, named export lists,
named re-exports and star/namespace re-exports qualify only when the declaration's
own Oxc kind is `Type`. Erasure applies only at module top level. Function/block
statements keep their original type-declaration eligibility and abrupt-tail checks;
the four newly erased module-item families do not become body statements.
Specifier-level `type` inside an ordinary import/export is
not this admission: runtime module edges and module initialization remain unsupported.
This follows [type-only erasure](https://www.typescriptlang.org/docs/handbook/release-notes/typescript-3-8.html)
and the [declaration/specifier distinction](https://www.typescriptlang.org/tsconfig/verbatimModuleSyntax.html).

The same predicate excludes these items from runtime entry selection and charges
each original item once against the shared 256-statement budget. Original UTF-8
source bytes, directives, helpers, source order and 16 KiB bound remain intact.
No module is resolved or loaded. Type-only items cannot manufacture an exported
entry, numeric binding or runtime value. Existing SymbolId/value eligibility is
unchanged: unknown type-only names used as values reject; otherwise eligible
pristine globals and ordinary value shadows keep their existing behavior.

Corpus 49 adds 32 paired programs, including four exact original TS promotions,
and 33 classified negatives. No curated reference or Rust-only guard transfers,
retained diagnostic changes, IR/backend/runtime changes, dependency or ABI changes
are involved. That step recorded 1442 pairs, 979 rejections, 38 curated references;
56 groups classify 29 invalid sources, 141 resource restrictions and 809 open
requirements. Ambient declarations/augmentations and runtime module support remain open.

## Generic declaration metadata

Type parameters on otherwise admitted entry and helper function declarations erase
as unvalidated metadata. The original TypeScript Module AST and Semantic pass remain;
constraints, defaults and `const` type parameters do not create runtime bindings,
change numeric parameter eligibility or establish inferred runtime types. This follows
the declaration syntax in the [TypeScript generics handbook](https://www.typescriptlang.org/docs/handbook/2/generics.html).
Direct module calls erase explicit type arguments under
[their contract](#direct-module-call-type-arguments).
Known local arrow and runtime closure calls erase this metadata under
[the closure-call contract](async.md#closure-call-site-type-arguments); runtime
factory-result calls follow [their contract](runtime-closures.md#runtime-factory-call-site-type-arguments).
Pristine [unary Math calls](#math-intrinsic-type-arguments) and async
Promise.resolve/reject erase call-site types; see also
[the async contract](async.md#promise-intrinsic-type-arguments). Function-kind and
ordinary-parameter restrictions retain their profile guards; TypeScript
[`this` parameters](#typescript-this-parameters) erase separately.

Original source bytes, statement/depth budgets, SymbolIds, ordered argument snapshots,
helper signatures, const-write checks and numeric IR/Wasm remain unchanged. Corpus 50
adds 24 pairs, including three exact original exclusions, and 19 classified negatives.
Eleven retained function-shape diagnostics remove only the obsolete `non-generic`
wording; two belong to unchanged curated reference cases. No curated reference or
Rust-only guard transfers. One TypeScript runtime-forms assessment records partial
support; namespaces, enums and ambient forms remain open. That generic-declaration step recorded 1466 pairs,
995 rejections and 38 curated references; 56 groups classify 31 invalid sources,
144 resource restrictions and 820 open requirements. These are selected fixtures,
not an exhaustive language inventory.


## Primitive runtime boundary

`grunkalunka-runtime::Value` distinguishes undefined, null, booleans and numbers.
`ValueInstance` executes import-free `(f64,f64)->(i32,f64)` modules and returns that
sum type, renewing the same fuel budget as `NumericInstance`. Invalid tags or
noncanonical non-Number payloads return errors. The numeric ABI remains available.
See [ADR0002](adr/0002-tagged-primitive-values.md) for the wire contract and alternatives.
`compile_value(source, typescript)` now emits this ABI through the original Oxc
parser/semantic pass, explicit evaluator and verified IR. `compile` and the original
`compile`/`wat`/`eval` CLI commands retain the numeric profile and its artifacts/diagnostics.
The `compile-value`/`wat-value`/`eval-value` commands select the primitive-return profile.

The value profile admits explicit returns of null, unresolved global `undefined`,
Boolean literals/comparisons/negation/immutable Predicate cells, and admitted Number
expressions. Conditional arms may return different primitive kinds. Comma-expression
prefixes retain the existing discarded-expression contract; only the final operand
uses General evaluation. TS assertions and declaration metadata do not establish
runtime kinds. An initialized Number binding named `undefined` remains a Number.

The entry has two Number parameters and a General result. Helpers retain Number
parameters/results, including the existing 1000-source-parameter limit. A direct call
to the entry can produce a General result. Conditions convert it with ToBoolean;
using it in a numeric operand or numeric helper return remains rejected.
Original symbol identity, argument snapshots, source budgets and selected-arm effects
are preserved. Scalar computations retain scalar IR until an explicit `Pack` creates
a General value; there is no heap allocation or NaN boxing.

The separate [primitive-return tests](../crates/grunkalunka-runtime/tests/compiled-values.rs)
exercise 27 JS/TS pairs, 54 compiled modules and 14 input pairs: 756 calls per Wasm
engine (1512 comparisons against original JS). These finite cases do not promote
numeric-corpus or curated rejection fixtures. At that primitive-return step, corpus 50 retained 1466 pairs and 995
rejections under the numeric profile. General parameter writes, compound/update/logical assignments, mixed-kind
operators beyond strict equality, numeric coercions, empty/implicit returns, strings/objects/BigInts and
general heap integration remain open. Logical expressions still use the
existing scalar operand contracts; this is not general JavaScript expression support.


### CLI value protocol and separate reporting

Both evaluation profiles read the same two 16-digit hexadecimal binary64 input
patterns per line, with at most 4096 lines. `eval-value` writes one line per successful
call: `undefined`, `null`, `boolean:0`, `boolean:1`, or `number:<16 lowercase hex digits>`.
Number output keeps the runtime's bits, including signed zero and NaNs. Compatibility
comparisons use NaN class rather than requiring an identical NaN payload.
Value runtime errors include their cause chain; numeric error formatting is unchanged.
The evaluator uses `ValueInstance`, including its import policy, typed signature and
renewed fuel. Compilation completes admission/encoding before creating a new output;
existing files are never overwritten.

`node scripts/poc.mjs` builds offline and runs both profile reports. The separate
[primitive profile runner](../tests/compatibility/primitive-values-check.mjs) executes
46 JS/TS pairs on 14 input pairs: 2576 comparisons with original JS across Wasmtime
and Node-Wasm. It checks 4 rejected pairs and six CLI control groups, covering input
validation/batch bounds, signature separation, no-overwrite/no-artifact failures and
fuel exhaustion. Its report records exact sources, artifact/output hashes, input bits,
compiler/lock hashes, host versions, standard references and invocation results.

Twelve exact original numeric rejection sources (`boolean`, `null`, `comparison`,
`predicate-conditional-numeric-return`, and `logical-unsupported-4` through
`logical-unsupported-7`, `discarded-number-rhs`, `const-boolean-assignment-rhs`,
`discarded-predicate-binding-reject-assignment-result` and
`predicate-conditional-assignment`) execute successfully in this value profile;
the report also verifies their continued numeric-profile rejection. This is
profile-specific support, not removal of those twelve numeric rejections. The four selected value rejection pairs are not an
exhaustive value-profile gap inventory. Numeric and value reports live separately
under `target/compatibility-runs/` and `target/value-compatibility-runs/`.

## Primitive strict equality

Both profiles admit `===` and `!==` between admitted Undefined, Null, Boolean
and Number expressions in predicate positions. The Value profile can also return
the Boolean comparison result. Different kinds compare unequal; Numbers retain
ECMA-262 equality (`NaN` differs from itself, and both signed zeros compare equal).
Boolean payloads compare by value; null and undefined each equal only their own kind.
See [IsStrictlyEqual](https://tc39.es/ecma262/multipage/abstract-operations.html#sec-isstrictlyequal).

Operands are evaluated once, left to right, into snapshots before comparison.
Existing Number/Number and same-kind scalar Boolean comparison paths retain their
original IR and Wasm. A bounded, non-emitting Number-result shape scan routes those
paths; actual lowering still validates every operand. Symbol identity determines
bindings and calls. TypeScript assertions and return annotations never prove runtime kinds.
Other admitted operand shapes use General tag/payload pairs and produce Predicate IR.

Corpus 51 promotes eight exact original rejection sources, including `gap-null`
and `gap-undefined`, with their original independent `(4,2) -> 4` curated goldens.
Ten further paired programs cover conditional/sequence operands, effects, shadowing,
helpers and contradictory TS annotations. Totals are 1484 pairs, 987 rejections and
36 curated references; the 56 groups retain 31 invalid sources, 144 resource
restrictions and 812 open requirements. A separate runtime matrix checks all 144
pairs of twelve primitive representatives with both strict operators and both
profiles: 576 modules executed by Wasmtime and Node against standard-derived results.
These finite fixtures do not establish complete language support.

Loose equality, General parameter writes,
General helper parameters/results, strings, BigInts and objects remain separate work.
Strict equality does not coerce operands and adds no heap or host capability.

## Immutable General bindings

Initialized `const` identifiers can hold admitted primitive expressions, including
null/undefined, mixed-kind conditionals, sequences and aliases of earlier General
bindings. Existing scalar Number and immutable Predicate initializer paths remain
specialized. Other immutable initializers use General evaluation, which still rejects
unsupported source operations and preserves original source depth charges.

Each General cell occupies a tag/payload pair of Wasm locals; scalar cells retain
one local. Logical SlotIds map to physical offsets independently of snapshot ValueIds.
Initialization stores both components and a read snapshots both components. This
applies in helper bodies as well as the entry, in either result profile. Parameters
and helper results remain Number-only. TS annotations do not select cell kinds.

Bindings become visible only after their initializer. Shadowing, TDZ, const writes,
lexical region ownership and per-entry loop initialization keep their existing rules.
General aliases can be returned through the Value profile, used in primitive strict
equality, or discarded as identifier expressions, including erased wrappers.
Numeric coercion, General compound/update/logical assignments and implicit
initialization remain separate work. A numeric return of a General binding is
rejected explicitly even when its current payload happens to be a Number.

Corpus 52 adds ten paired programs, including one exact original numeric rejection
promotion, for 1494 pairs, 986 rejections and 36 curated references. Two retained
rejections now diagnose their unsupported numeric read after successful initialization:
`annotation-runtime-null` and `predicate-conditional-numeric-local`. Their original
sources and inventory hashes remain unchanged. The separate Value-profile fixture
`general-local` transfers from rejection to execution with its original JS/TS sources;
that step recorded 20 pairs and seven selected rejection pairs.

## General primitive truthiness

Conditions, logical negation and predicate-position conditional/logical composition
admit null, unresolved global undefined, General bindings and General entry
call results. Each operand is captured once. Existing Number and Predicate paths
remain unchanged. The [ToBoolean rule](https://tc39.es/ecma262/multipage/abstract-operations.html#sec-toboolean)
makes null, undefined, false, signed zero and NaN false; true and other represented
Numbers are true. TypeScript assertions never change runtime truthiness.

`GeneralTruthy` converts one visible General snapshot into a Predicate. The current
canonical representation makes its payload alone sufficient: nullish payloads are
+0, Boolean payloads are 0/1, and Number payloads retain their value. Emission tests
`abs(payload) > 0`, which also rejects NaN. This proof covers only the four admitted
kinds; String, BigInt, object and HTMLDDA semantics are not represented.

Existing predicate short-circuit regions preserve skipped effects while still
validating all source branches. Nullish coalescing, numeric
coercion, General parameter writes, compound/update/logical assignments and additional runtime kinds remain separate work.

Corpus 53 adds sixteen paired programs, reaching 1510 pairs, 986 rejections and
36 curated references. No original numeric rejection transfers in this step.
The separate Value profile promotes `general-condition` with its exact original
JS/TS source: 21 pairs, six selected rejection pairs and 1176 engine comparisons.
The runtime matrix covers 144 modules with standard-derived goldens plus 48
conditional/loop/effect modules across JS/TS, both profiles and both engines.

## General-valued logical selection

`&&` and `||` accept admitted General operands in primitive value positions.
The left operand is evaluated and captured once. `GeneralTruthy` supplies its
condition; `&&` selects the right operand only for truthy left values, while `||`
selects it only for falsy left values. The skipped arm yields the original left
snapshot and the selected arm yields the right snapshot, preserving kind and
payload rather than returning a Boolean. Both source operands must be admitted.
See [logical evaluation](https://tc39.es/ecma262/multipage/ecmascript-language-expressions.html#sec-binary-logical-operators-runtime-semantics-evaluation).

The existing pending logical continuations build a General-valued `If`; no new IR
operation, heap, import, ABI or dependency is introduced. Number-only logical trees
retain scalar evaluation followed by the existing Pack in the Value profile.
Old Number/Predicate discard routes also remain unchanged. Newly eligible discarded
logical expressions use General evaluation only after those original classifiers.
TypeScript wrappers retain source depth charges and never establish runtime kinds.

Corpus 54 promotes four original numeric rejection observations of three distinct
source strings, preserving their IDs and hashes, and adds sixteen other paired
programs. Totals are 1530 pairs, 982 rejections and 36 curated references. One retained
source, `predicate-logical-numeric-local`, now diagnoses its unsupported numeric read
after successful General initialization. A General binding still cannot be returned
through the numeric ABI or used in a numeric operand without further support.

The Value profile adds four exact remaining numeric rejection sources, reaching
25 pairs, six selected rejection pairs and eight recorded numeric origins. The
runtime matrix executes 1152 JS/TS modules across both profiles and engines, checking
selected kinds, signed zero, NaN and strict-equality observations; 38 effect modules
check selected/skipped effects and aliases. Twelve saved prior numeric logical
Value-profile modules also retain exact WAT/Wasm. These are finite coverage witnesses.
Nullish coalescing, numeric coercion, General parameter writes and General logical
assignments remain separate work.

## Write-aware mutable General locals

Initialized `let` locals can change represented primitive kind through plain `=`
assignments, including a Number-initialized local later receiving null or Boolean.
A readonly pass over Oxc's original nodes and SymbolIds classifies storage from
initializers and plain writes, propagating requirements through aliases. Existing
Number-only locals keep scalar cells; immutable Predicate const specialization
also remains. TypeScript annotations never prove a runtime kind. The
[storage decision](adr/0003-local-storage-planning.md) records the conservative
fixed point, alternatives and node-index memory tradeoff.

Planning does not publish bindings or create live aliases. An alias captures the
value at its own initialization; later writes affect only the target cell. Normal
TDZ, const-write, lexical-owner and per-loop-entry initialization checks remain.
All source-local/statement/expression budgets retain their existing meaning.
Parameters retain Number source cells and the existing signature.

Plain assignment captures its RHS once, stores it and returns that snapshot.
A General result preserves tag/payload. In an admitted Number-result position,
lowering captures a Number RHS, packs it only for the General store and returns
the original Number snapshot. Conditions explicitly apply ToBoolean; no implicit
numeric conversion is introduced. General compound/update/logical assignments,
General parameter writes and implicit initialization still fail with source errors.

Corpus 55 promotes eight exact original rejection observations and adds sixteen
other paired programs: 1554 pairs, 974 rejections and 36 curated references. The
56 groups classify 799 open, 144 resource and 31 invalid observations. Two remaining
mutable Boolean numeric-read diagnostics advance past initialization without
changing their source hashes. The separate Value profile adds four mutable cases,
reaching 29 pairs, six selected rejection pairs and eight exact numeric origins.
The runtime transition matrix checks 576 JS/TS modules across both profiles and
engines, with additional alias, assignment-result, scope and budget witnesses.

## Explicit primitive numeric conversion

Unary `+`/`-` and binary `+`, `-`, `*`, `/`, `%` now accept admitted operands
of the four represented primitive kinds. A typed `NumberFromGeneral` operation
implements the [ToNumber algorithm](https://tc39.es/ecma262/multipage/abstract-operations.html#sec-tonumber):
undefined becomes NaN, null/false become +0, true becomes 1, and Number retains its
payload. Strings, BigInts, Symbols and objects are not represented by this operation.
For the admitted primitive domain, arithmetic follows
[ApplyStringOrNumericBinaryOperator](https://tc39.es/ecma262/multipage/ecmascript-language-expressions.html#sec-applystringornumericbinaryoperator)
without a string-concatenation branch.

The pending evaluator keeps existing Number and Predicate operand paths before
using General evaluation plus conversion. Original operands are evaluated once,
left before right, with captured values retained across later writes. Conditional,
logical, sequence and plain-assignment results can supply General operands.
General-returning calls can supply arithmetic operands in the Value profile.
Numeric return and parameter contracts remain unchanged. This does not add
relational/loose equality conversions, compound/update operators, additional
bitwise/shift operands, Math intrinsic conversions or additional source kinds.

Corpus 56 promotes nineteen exact original numeric rejection observations and
adds sixteen other paired programs: 1589 pairs, 955 rejections, 36 curated references,
and 780 open/144 resource/31 invalid observations across 56 groups. The separate
Value profile promotes the exact `coercion` sources and adds four programs, reaching
34 pairs, four selected rejected pairs and 1904 result comparisons. The exact former
`general-number-call` rejection sources now compile but recurse unconditionally;
they are retained as two fuel-exhaustion observations, excluded from result
comparisons and feature-completion counts. Existing five control groups remain,
with a sixth for that termination-only case.

The runtime matrix checks 2976 JS/TS modules across both result profiles and engines
against fixed numeric goldens, including signed zero, NaN, infinities and subnormals.
Additional effect, scope, call and original-source witnesses are finite evidence;
they do not establish exhaustive language compatibility.

## Source parameter cells

Parameters can receive represented primitive kinds through plain `=`. A readonly
plan selects a General source cell when initial Number values and later writes
cannot remain Number. The physical signature and input slots stay Number; selected
cells are initialized by loading and packing those incoming values before body
execution. Original SymbolIds then resolve to the initialized source cell.
[ADR 0004](adr/0004-general-parameter-cells.md) records the representation,
alternatives and worklist analysis.

Number-only parameters retain their previous cells and artifacts. General cells
keep captured assignment results and aliases; later writes cannot change an
already captured value. Entry and helper functions use the same rule. Generated
parameter storage does not consume the source-local budget. Existing source,
statement, local, parameter-count, signature and execution limits remain.
General call arguments, defaults/rest/destructuring and compound/update/logical
writes remain separate requirements. Discarded comma expressions with a final
General result also remain a separately observed gap.

Corpus 57 adds sixteen numeric pairs, reaching 1605 pairs with the same 955
rejections and 36 curated references. Seven rejection diagnostics advance from
parameter writes to numeric reads/returns of General cells; their exact sources
and inventory records remain. The Value profile executes the four distinct
original JS sources represented by those seven observations, with four pinned
numeric origins, and adds four parameter cases: 42 pairs, four selected rejected
pairs, twelve numeric origins, 2352 result comparisons and six control groups.
The two existing termination-only observations remain outside result comparisons.

Finite runtime coverage includes 96 kind-transition modules, 64 snapshot/effect
modules, a 1000-parameter helper with a changed source parameter, and the unchanged
128-source-local budget. A 1000-parameter dependency chain is compiled/validated
without claiming execution within the normal call-fuel budget. Its discarded
sequence ends with scalar zero to isolate that existing expression-routing gap.

## Discarded primitive expressions

When an expression result is unused by the supported function contract, lowering
still evaluates it and performs GetValue. Nullish literals and admitted General
sequence/conditional/call results can now be discarded. Existing positive General
binding/assignment, Predicate, General logical and Number routes retain priority;
only the remaining expressions use General evaluation followed by Forget.
No numeric conversion is added. The same original AST nodes, pending continuations
and source-depth charges remain in use.

Sequence operands retain left-to-right evaluation, and only a selected conditional
or logical branch executes. Discard does not excuse TDZ, unknown references,
const writes, unsupported operands in unselected branches, source budgets or return
policies. General calls keep their existing argument/signature contracts. No new
operator, source kind, host capability, ABI or IR operation is introduced.

Corpus 58 promotes four exact original numeric observations and adds sixteen
other pairs: 1625 pairs, 951 rejections, 36 curated references, and 776 open/144
resource/31 invalid observations in 56 groups. Remaining rejection diagnostics
and records retain their original identities. The Value profile adds four cases,
reaching 46 pairs, four selected rejected pairs, twelve numeric origins, 2576 result
comparisons, six controls and the same two termination-only observations.

Finite runtime checks cover 288 primitive-form modules, 64 effect modules, fourteen
exact former guard modules and existing depth/statement/local limits. The original
1000-parameter chain that ended in a discarded General assignment now compiles and
validates without a trailing scalar. It is instantiated/validated in both engines;
no execution or call-fuel result is claimed for that large witness.

## Loose equality of represented primitives

Loose `==` and `!=` support the four represented primitive kinds: undefined,
null, Boolean and Number. Both nullish kinds compare equal to each other; neither
compares equal to a Boolean or Number. Boolean/Number comparisons use the Boolean
numeric value. NaN remains unequal, and signed zeros compare equal. This follows
[ECMAScript IsLooselyEqual](https://tc39.es/ecma262/#sec-islooselyequal).
String, BigInt, Symbol, objects and the optional IsHTMLDDA behavior remain outside
this domain; the curated string-coercion equality gap remains rejected.

The typed `PrimitiveLooseEqual` operation consumes two General snapshots and
produces a Predicate. With canonical nullish payloads of +0 and Boolean payloads
of 0/1, emission compares the nullish/non-nullish partition and the numeric
payload. This formula depends on the four-kind invariant; adding another kind
requires revisiting it. Both operands evaluate once, left to right. Existing
positive Number comparisons and strict equality retain their previous routes.

Corpus 59 promotes 19 exact rejection observations (17 distinct JS sources),
paired with TypeScript companions, and adds effect and type-wrapper cases:
1660 pairs, 932 numeric rejections and 36 curated references. The 56 inventory
groups now contain 757 open requirements, 144 resource restrictions and 31 invalid
sources. No retained rejection diagnostic changes. Value reporting adds four
cases, reaching 50 pairs, four selected rejected pairs and 2800 result comparisons;
twelve numeric origins, six control groups and two termination-only observations
remain unchanged. These finite cases do not establish complete language support.

## Primitive numeric updates

Prefix/postfix `++` and `--` now admit initialized mutable identifier bindings
holding undefined, null, Boolean or Number. Within this represented domain,
[ToNumeric](https://tc39.es/ecma262/multipage/abstract-operations.html#sec-tonumeric)
uses the existing numeric conversion. Lowering loads once, converts the old value,
adds/subtracts one and stores a canonical Number in the original cell. Postfix
returns the converted old Number; prefix returns the new Number, following
[update-expression evaluation](https://tc39.es/ecma262/multipage/ecmascript-language-expressions.html#sec-update-expressions).
Existing Number slots retain their scalar operation sequence. No new IR operation,
ABI, dependency or storage-planning rule is needed.

Const writes, TDZ, unknown/function/property targets, source budgets and numeric
return restrictions remain in force. BigInt, String and object update semantics
remain separate requirements. Compound and logical assignments are separate work.

Corpus 60 adds 20 paired programs, reaching 1680 pairs. The existing rejection
inventory stays at 932 records and 36 curated references: none of those original
negative programs is newly admitted by this unit. Three exact former Rust update
guards are now executed. Value reporting adds four pairs, reaching 54 pairs and
3024 result comparisons, with four selected rejected pairs, twelve numeric origins,
six control groups and two termination-only observations unchanged. Finite update
coverage includes 384 modules with independent numeric goldens and 64 effect/order
modules across JS/TS, both profiles and Wasmtime/Node.

## Implicit let initialization

A bare `let` identifier initializes canonical Undefined when its declaration
executes, following [lexical BindingEvaluation](https://tc39.es/ecma262/multipage/ecmascript-language-statements-and-declarations.html#sec-let-and-const-declarations-runtime-semantics-bindingevaluation).
It uses a General slot and the existing initialization/publication path. The value
is intrinsic; a lexical binding named `undefined` cannot change it. Declarators
execute in source order, and declarations inside loops initialize on each execution.
Existing explicit-initializer Number/Predicate/General routes retain their operations.

Pre-declaration reads, initializer self-reference, shadowed TDZ references, missing
const initializers remain outside this implicit-let slice. Later managed binding and function-scoped var sections describe
their separate admission. Scope and local/statement limits are preserved. No IR, ABI,
capability, dependency or storage-planning change is introduced.

Corpus 61 promotes four exact original sources (three JS, one TS) and adds sixteen
pairs: 1700 pairs, 928 numeric rejections, 36 curated references. The 56 inventory
groups classify 753 open, 144 resource and 31 invalid observations. In that revision,
the curated bare-let assignment ran only in the Value profile. Value reporting
reaches 59 pairs and 3304 result comparisons,
with four selected rejected pairs, six control groups and two termination-only
observations unchanged. Coverage includes 56 fixed-golden modules, 64 effect/order
modules, shadowed `undefined`, loop reinitialization and a default-kind mutation.

Corpus 199 executes the original `let x; x=a; return x;` in both profiles.
The numeric path reads a General slot when source analysis proves the value
at that read is a Number. A possible skipped assignment, undefined value,
or nonnumeric alternative keeps the numeric result guarded.

Corpus 200 erases TypeScript definite-assignment assertions on ordinary local
`let` and `var` declarations. An asserted local still reads as undefined until
assignment, and a lexical declaration retains its temporal dead zone. The
annotation supplies no runtime Number proof.

## Primitive arithmetic compound assignments

The five arithmetic `+=`, `-=`, `*=`, `/=` and `%=` operators now admit represented
primitive RHS values and mutable Number/General identifier targets. Lowering captures
the old left value before evaluating the RHS, computes a Number, stores it in the
original slot and returns that Number snapshot. General slots receive a canonical
packed Number; Number slots retain scalar storage. This follows
[compound-assignment evaluation](https://tc39.es/ecma262/multipage/ecmascript-language-expressions.html#sec-assignment-operators-runtime-semantics-evaluation).

RHS evaluation uses the existing arithmetic conversion. A captured General left
value uses the existing NumberFromGeneral operation before the binary operation.
Conversions are pure for the four represented primitive kinds. Adding object or
other observable conversion behavior requires revisiting conversion order; this
unit does not admit those kinds. Existing positive Number operand paths retain
output. No IR, ABI, dependency or storage-planning change is introduced.

Const/TDZ/property/function targets and source budgets retain their restrictions.
String/BigInt/object semantics and bitwise, shift, exponent and logical compound
assignments remain separate requirements. Numeric General-cell return restrictions
remain; the assignment expression itself has a Number result.

Corpus 62 promotes five exact rejection observations (three distinct original JS
sources) and adds sixteen other pairs: 1721 pairs, 923 numeric rejections and 36
curated references. The 56 inventory groups contain 748 open, 144 resource and 31
invalid observations. No retained rejection diagnostic changes. Value reporting
adds four cases, reaching 63 pairs/3528 comparisons; thirteen numeric origins,
four selected rejected pairs, six controls and two termination-only observations
remain unchanged. Runtime coverage includes 1280 independent-golden modules,
64 effect/order modules and 26 exact former Rust guard modules across eligible
JS/TS/profile combinations, plus two semantic mutations.

## Primitive relational comparisons

`<`, `<=`, `>` and `>=` admit the four represented primitive kinds through
General relational comparison or the proven Number specialization. Undefined
converts to NaN,
null to +0, and Booleans to 0/1. All four relations are false when either converted
operand is NaN. In particular, `<=` and `>=` cannot be implemented as simple
negations of the opposite strict relation. This follows
[IsLessThan](https://tc39.es/ecma262/multipage/abstract-operations.html#sec-islessthan)
and [relational evaluation](https://tc39.es/ecma262/multipage/ecmascript-language-expressions.html#sec-relational-operators-runtime-semantics-evaluation).

Both operands evaluate once, left to right, retaining the left snapshot across RHS
writes, including `>`/`>=`. Conversions are pure for these four kinds. Equality
routes and their strict Boolean specialization remain separate; positive Number
operand paths retain their previous output. General operands now use the logical
`RelationalCompare` operation, retaining their kinds until comparison. ABI,
dependencies, storage planning and source budgets stay unchanged. Strings, BigInts,
Symbols and user-defined observable ToPrimitive conversion remain outside this
primitive domain. The async intrinsic Error extension also supports relational
comparison of its fixed equal primitive strings; see
[General relational IR](ir.md#general-relational-comparisons).

Corpus 63 promotes two exact original JS observations and adds sixteen pairs:
1739 pairs, 921 numeric rejections and 36 curated references. Its 56 inventory
groups contain 746 open, 144 resource and 31 invalid observations. No retained
rejection diagnostic changes. Value reporting adds four pairs, reaching 67 pairs
and 3752 comparisons; thirteen numeric origins, four selected rejected pairs, six
control groups and two termination-only observations remain unchanged. Coverage
includes 1024 independent-golden modules, 64 effect/order modules, twelve exact
former Rust guard modules and an operand-order mutation, across JS/TS and both
profiles. Predicate-depth, local and statement limits retain their guards.

## General logical assignment

Initialized mutable identifier cells admit `&&=` and `||=` for represented
Undefined, Null, Boolean and Number values. Following
[logical-assignment evaluation](https://tc39.es/ecma262/multipage/ecmascript-language-expressions.html#sec-assignment-operators-runtime-semantics-evaluation),
lowering captures the old value once, tests its truthiness and evaluates/stores the
RHS only when selected. The result is the exact selected RHS or skipped old
snapshot, preserving kind, signed zero and NaN class. Later writes cannot change it.
The complete RHS must still be admitted when runtime selection would skip it.

Read-only storage planning includes possible logical RHS writes and propagates
kind changes through alias dependencies. Number-initialized locals and source
parameters can therefore use existing General cells; physical Number parameters
and Number-only paths remain unchanged. Existing General `Load`, `GeneralTruthy`,
typed `If` and selected-child `Store` operations suffice, without new IR or ABI.
Numeric results use an explicit admitted conversion such as `+(value ||= true)`;
a General assignment result is still rejected in a Number-only return position.
Const/TDZ/property/global targets, `??=`, unrepresented kinds and source budgets
retain their restrictions.

Corpus 64 adds twenty numeric pairs, reaching 1759 pairs and 921 rejections with
all 36 curated references retained. Eight individually pinned diagnostics advance
to the General-result restriction; no numeric rejection is promoted. The Value
profile adds six pairs, including two unchanged numeric rejection sources, reaching
73 pairs/4088 comparisons and fifteen numeric origins. Four selected rejected
pairs, six controls and two termination-only observations remain. Runtime tests
cover 1600 independent-golden modules, 64 effect/order modules and sixteen exact
former Rust guard modules across eligible JS/TS/profile combinations. Two semantic
mutations detect a missing selected Store and reversed branch selection.


## Local arrow calls and shared captures

Synchronous arrows with expression or block bodies can be bound to `const`, aliased by another
`const`, or called immediately. Source-known calls require all declared inputs and
admit up to 1,000 supplied ordinary arguments. Surplus arguments evaluate once,
left-to-right in caller scope, then their values are discarded before formal cells
are bound. Discarded primitives/functions retain their effects and validation.
This includes known factories and awaited known async calls; an argument rejection
occurs outside the callee's rejection boundary. Runtime function values and factories
also admit surplus arguments, preserving the saved callee pair and passing only
declared inputs through their frames. Top-level numeric helpers follow the same
supplied-count rule while keeping Number declared inputs and results. Missing,
spread and optional local calls remain unsupported; call-site types erase. Known
scalar-result local calls also accept represented primitive inputs (Undefined, Null, Boolean and Number)
when the arrow's result kind is independently established. For example,
`(x=>+x)(null)` yields Number zero while `(x=>x===null)(null)` yields Boolean true.
Arguments retain their kinds and left-to-right snapshots in fresh mutable parameter
cells, including cells captured by nested arrows. Awaited known async calls share
this argument path. Inputs with a positive Number shape proof retain their
original representation.
Known scalar actuals also contribute to formal storage and result facts: in the
primitive-value profile, `(x=>x)(null)` returns Null instead of assuming a Number
formal. These facts propagate through known aliases, calls, writes and captures;
function-valued inputs retain separate call-site specialization. Number entries
still require an explicit conversion, such as `+(x=>x)(null)`, for a General result.
Ordinary helpers and exported parameters retain their Number contracts. Runtime
closure signatures and lifted parameter slots now use the separately inferred
input kinds. Their callers preserve General argument snapshots and box Number
values when required by the callee. Storage after a parameter write is a separate
fact: a Number input can keep its original ABI and be copied into a General cell.
Known inlined calls contribute storage/result facts without widening the private
ABI; its input kinds follow runtime call requirements.
Strings, arrays and objects are outside this primitive domain.
Argument expressions with unresolved call-result shapes do not establish General
formal facts. Their input-dependent result inference remains separate work; the
existing Number factory depth boundaries and actual value checks are retained.
Known concise and block-bodied factories also accept these primitive inputs when
their returned function signatures are independently established. For example,
`(x=>()=>+x)(null)()` yields Number zero. Each application retains fresh parameter
cells for its returned closure; argument effects finish before those cells are
bound. Callback inputs and ordinary scalar inputs can be mixed without coercing
the function pair or the primitive value. See [returned closures](returned-closures.md).
Parentheses and erased TypeScript wrappers preserve the underlying function; annotations do not coerce values.

Known concise arrow factories can also return an arrow or immutable closure
alias into a `const` binding. New arrows retain fresh creator parameter cells;
existing returned aliases keep their cells. Leaf calls retain the numeric contract.
See [returned closures](returned-closures.md)
for specialization, the shared generation budget and remaining function-value gaps.

Initialized local function values can also be selected at runtime and called through
an identifier or alias in the Number, primitive and primitive async profiles. Internal code/environment
pairs and table calls retain typed captures; packed argument frames handle up to
1,000 logical Number/callback arguments with fixed physical parameter lists. The
exported ABI is unchanged. See [runtime closures](runtime-closures.md) for the bounded source forms,
environment verifier, allocation, async frame retention and remaining general-value exclusions.
`let` function slots support same-full-signature `=`, `&&=`, `||=` and `??=` assignments
and constructor aliases. The shared logical-assignment cursor uses typed function
loads, stores and joins: functions are truthy and non-nullish, so only `&&=` selects
its RHS. No new IR operation or representation is needed.
An indirect call captures its callee pair before argument side effects or await;
assignment cannot retroactively change that snapshot. Captured mutable function
slots can be rebound and can form recursive calls through initialized cells.
Known local arrows and factories also accept fixed-signature scalar-result callbacks.
Original-symbol demand analysis checks fixed callback arities through aliases and
forwarding; actual specialization initializes typed function parameter cells.
See [local callback arguments](local-callback-arguments.md) for snapshot order,
factory capture and definition checking. Runtime-selected higher-order functions
accept finite scalar-result callbacks, including callbacks taking callbacks; [runtime factories](runtime-function-results.md)
return function pairs with Number, General or these callback parameters through a separate private pair-return call
type. Selected and assigned signatures include both parameter and result kinds.
Complete block creators use the existing owned-return query and typed `InlineCall`
boundary for branches, loops and early returns; their implicit/bare or mixed-kind
creator completion remains rejected. The signature query and concise-only guard
were extended without a new IR operation or backend path.
Returned functions may themselves return functions through strictly earlier,
acyclic signature IDs. The shared result validator walks that chain without native
recursion, admitting Number parameters or acyclic scalar-result callbacks at each
returned layer; primitive leaves
retain the existing General or Number call ABI. Exact signature matching remains.
Returned callbacks retain both code/environment fields in the existing ordered
argument frames and mutable parameter cells, including across async caller waits.
Callback arguments return Number or General represented primitives; their
parameters may themselves be callbacks. Original-symbol shape refinement uses
concrete constructors and demanded formal forwarding without forcing generic identity formals. Both refinement phases
are bounded to eight rounds. The IR verifier walks callback parameter graphs
iteratively, checking earlier signature references, Number/General results and widths.
Primitive input facts follow actual constructors through demanded callback formals,
including aliases, forwarding and captures. Generic identity formals keep separate
call-site specialization. General-result callback facts propagate through storage planning and constructor
signatures rather than retaining a Number assumption. Async callbacks,
General parameters on ordinary helpers/exports and cyclic callback type metadata remain unsupported.

Source-known computed callees contribute scalar argument/result facts, including
returned factory closures used in `id(make(a)())`. Complete Number-return proofs
are retained by original call-node identity and reused by storage planning,
argument specialization and signature queries. Fallthrough or missing return
values do not establish Number. Unresolved callees retain their previous guard;
the query emits no source effects and changes no runtime calling convention.

Constructors that share a source-known runtime function value can join Number and
General scalar input requirements, position by position at matching logical arity.
The existing Number dependency worklist and runtime-input facts converge together:
a joined General formal has General cell storage, and its result dependencies can
affect downstream callers. Callback positions stay on their separate signature
path. Source writes and known inlined calls still affect storage without seeding
a General private input requirement. Other complete-signature, result-kind and
resource guards remain in force; no new IR operation or calling convention is used.
Resolved callee constructor groups participate even without a bound symbol, so
immediate conditional/logical calls and known factory/forwarded results reuse the
same input-kind join. Groups are deduplicated by constructor identity. Original
semantic bindings, erased wrappers and the existing return-origin query limits
remain authoritative; discovery does not run callee or argument effects.

The compiler specializes these statically known calls into the caller's typed regions.
Capture metadata records lexical SymbolIds and original variable slots. A call
reads the current contents of those slots, and writes from sibling closures share
the same cells. Capturing a value does not snapshot it. Arguments evaluate left to
right before entering the body, with fresh parameter slots per expansion; caller
bindings are restored after lowering the body. Unused arrow bodies are checked in
a scratch lowering context without emitting their effects into the caller.

Block bodies can use the admitted statements, local declarations, branches and
loops, and must return a Number on every structural path. A typed `InlineCall`
region gives the body its own return boundary: an early return ends the closure
call, then the caller continues. Captured writes remain visible to the caller.
Fresh locals and nested closure metadata belong to that specialization. The body
has its own loop-control and return-type context, including in primitive or async
callers; it cannot break the caller's loop or settle the caller's async result.

Actually referenced captures now use stable typed cells in a bounded private
guest-memory arena. Helpers can return while their cells remain intact; external
invocations reset the arena and internal recursion preserves it. The async frame
retains cell pointers across jobs. This adds a storage lifetime prerequisite,
without admitting returned function values. See [captured cells](captured-cells.md)
for layout, the 1 MiB bound, reclamation and remaining environment work.

The original source limits still count source locals/statements. Generated arrow
parameter slots do not consume the source-local quota. Separate generation limits
allow at most 256 arrow-call expansions per function and at most 128 nested
expression regions while expanding a concise arrow. Block calls additionally allow
eight active block-body expansions and 128 aggregate nested regions across their
statement/expression callers. This bounds the statement lowerer's native recursion;
the eight-call case is exercised on a 2 MiB thread stack. Source nesting inside each
body is checked independently. Body statements and locals are charged once at the
definition, including unused bodies; aliases and specialization do not recharge them.
These limits bound specialization, not JavaScript
language validity or runtime termination; the existing runtime fuel is unchanged.

Captures must already be initialized when the arrow is defined. General first-class
function values, recursive initialization, implicit undefined returns, defaults/rest,
optional/generic calls, lexical `this`/`arguments` and async arrows remain outside
this slice. General closure environments remain subsequent work; numeric suspension
is available in the separate [async profile](async.md).

Corpus 65 adds 22 pairs, including the two exact original `gap-call` and
`gap-closure-capture` sources retained with their hashes. It has 1781 pairs,
919 rejections and 34 curated references; 744 observations remain open requirements,
144 resource restrictions and 31 invalid sources. The other 919 original rejection
sources retain their diagnostics. This is a demonstrated closure slice, not full
closure or async support. See the
[arrow creation semantics](https://tc39.es/ecma262/multipage/ecmascript-language-functions-and-classes.html#sec-runtime-semantics-instantiatearrowfunctionexpression).

Known concise local calls also return existing same-arity function pairs and can
be invoked immediately. Classification is effect-free; actual arguments execute
once in caller order. See [local function results](local-function-results.md).

Represented synchronous function values now enter Boolean contexts through their
existing typed value evaluator and a true predicate. Source expression effects run
once without invoking the tested function. Numeric coercion and function transport
remain separate; see [function truthiness](function-truthiness.md).

## Binary nullish coalescing

Binary `??` admits Undefined, Null, Boolean and Number operands in the Value and
async profiles. It evaluates the left operand once and keeps its exact kind and
payload unless it is Null or Undefined. Only then does it evaluate the RHS.
False, zero, negative zero and NaN keep the left value. Both operands still undergo
source admission, scope checks and resource limits, even when RHS execution is skipped.

Number-only value positions admit `??` when both operands lower as Numbers.
Predicate contexts first select the primitive value, then apply ToBoolean; `0??b`
therefore remains false regardless of b. Discarded results retain operand effects.
Async operands preserve the selected awaits, fulfillment/rejection and catch behavior;
skipped awaits create no reaction jobs. TypeScript claims do not change these facts.

The three exact former numeric rejections in `primitive-nullish.mjs` now execute.
The Value profile also executes its original `nullish-operator` rejection and the
unchanged curated `gap-nullish` source. Its selected value is proven to be a Number,
so the numeric profile now evaluates its General join and then projects the result.
That result proof does not justify evaluating nullish operands in Number-only slots. The primitive
report at that step had 82 JS/TS
pairs, 16 exact numeric origins, 6 rejection observations and 4592 comparisons.

Function-only `??` still requires matching complete signatures. The constructor-free
`(x,y)=>x??y` selector now passes preliminary Number checking and specializes from
its actual function arguments. General function/primitive joins, String/BigInt/object
operands remain separate requirements. Mutable primitive `??=` and void are described below.
No dependency or host ABI changes.

## Primitive results from concise closures

Concise synchronous local arrows now return represented Undefined, Null, Boolean
and Number values through direct specialization and runtime closure calls. For
example, `const f=()=>null; const g=()=>false; let h=a?f:g; return h();`
retains the selected primitive kind. General results use the existing `(i32,f64)`
layout and a matching private table signature. Number-only bodies keep their
Number result specialization. Signature checks include the result kind.

Calls preserve callee and argument snapshots, captured cells, effects, and async
caller job order. Primitive results may initialize or update General cells and
enter predicates or explicit numeric coercions. Existing local function-return
paths can forward these closures; this includes the two former maintained
rejections `id(()=>true)` and a block returning `()=>true`. A dormant factory
containing `()=>true` is also valid when the entry returns a Number. Runtime factories
now return primitive-result leaves as well, while retaining Number leaf parameters
and matching full signatures. Arbitrary primitive arguments and
exported function values remain separate requirements. Primitive block returns
and suspending known async bodies are described below. All 916 numeric rejection sources and diagnostics
are unchanged. Nine maintained primitive corpus pairs exercise these results.

## Explicit primitive returns from block closures

Synchronous block-bodied local arrows now return represented primitive expressions
through specialization and runtime calls. For example,
`const f=()=>{if(a)return null;return false;}; return f();` preserves the selected
kind. Returns inside nested blocks and loops follow the existing structural
completion rules. A nested arrow's returns belong only to that nested arrow.
That initial slice required an explicit represented return on every structural
path; local bare and implicit returns are described below.

The existing typed `InlineCall` result now accepts General. The verifier checks
each return against the result type; existing backend layouts carry `(i32,f64)`
without a new IR operation or emitter path. Number bodies retain their Number
specialization, and function-returning bodies retain their existing signature
rules. Captured cells, argument/callee snapshots, early returns and loop effects
are preserved. Async callers retain primitive values across jobs and match native
fulfillment, rejection and catch ordering.

Eight additional maintained primitive corpus pairs brought that profile to 99 pairs
and 5544 comparisons. Suspending async arrow bodies are described below;
arbitrary primitive arguments, mixed function/primitive returns and expanded
runtime factories remain separate work.

## Local bare returns and normal completion

Synchronous local primitive closures now yield Undefined for a bare `return;`
or normal completion. A partial return such as `()=>{if(a)return b;}` retains
Number on its returning branch and Undefined on the other path. Empty bodies,
early returns, nested blocks and loop exits follow the same rule. The synthesized
value is intrinsic: a source binding named `undefined` cannot change it.

A read-only completion query uses the existing completion algebra to retain
Number specialization only when every structural path returns a Number. Lowering
then validates the body and adds the Undefined return only to normal paths.
Bare returns are admitted inside local primitive block lowering; existing entry
and named-helper completion contracts remain unchanged. Function/primitive mixed
returns still require a broader value domain. No IR operation, emitter path,
dependency or host ABI was added.

JS/TS tests compare native JavaScript, Node Wasm and Wasmtime for kinds, bit
patterns, captures, callee/argument snapshots and effects. Async callers also
match fulfillment/rejection and reaction-job order. Ten additional maintained
primitive corpus pairs bring that profile to 109 pairs and 6104 comparisons.

## Directly awaited known async arrows

The async entry profile now admits directly awaited calls to known const, alias
and direct async arrows whose bodies return or throw represented primitives.
Ordered arguments and the synchronous body prefix execute before the caller's
reaction. Both body forms may await primitives or known async calls, including
rejected waits. Explicit block, bare and implicit primitive returns reuse
the existing local evaluation paths. TypeScript type claims do not replace the
actual result kind.

These async arrows have no ordinary scalar closure signature. Calls in other
positions and dynamic/mutable async function values remain rejected, as do
Promise/function-valued outcomes. Pristine
`Promise.resolve` wrapping is supported. A rejected async-call result would be a
Promise-valued reason and is rejected; awaiting the call first yields a supported
primitive reason. See [the async profile](async.md#suspension-and-host-jobs).

Known async bodies preserve their own await reactions before
the separate caller reaction. `const f=async()=>await a; return await f();` has
two jobs. Nested fulfilled calls, conditional waits, argument waits and retained
callback pairs use the same existing continuation state. Block bodies also retain
local/captured cells, loop control and early, bare or implicit return completion.
The structured General-result `AwaitCall` operation verifies a complete callee
return/throw region. Its async transformation sends each completion through the
caller's separate reaction, retaining nested callee catches and enclosing caller
catches. Arguments execute outside that protected region. Both settlement paths
count as one logical await site, and the existing runtime job bound still applies.
Synchronous emitters and lifted ordinary functions reject this operation. Number
results are packed at the boundary and keep their proved numeric use afterward;
immediately invoked async blocks without a positive Number proof keep General.
No dependency, Promise-object representation or host ABI was added.

The root async entry also fulfills intrinsic Undefined on bare return or normal
completion. Lowering adds that result only to normal paths, preserving existing
return/throw alternatives and await/catch reaction jobs. Numeric and primitive
entries and synchronous named helpers keep their explicit completion rules. Named
async helpers share async completion and adoption; see
[their bounded contract](async-named-helpers.md). Source bindings
and TypeScript return claims cannot replace the synthesized result.

Existing synchronous Number source helpers are also available in async programs.
Calls remain synchronous and preserve ordered argument snapshots around waits;
helpers keep ordinary local activations, existing arity limits and Number
completion rules. The async emitter retains verified logical function IDs by
placing `$advance` at ID zero and helper/lifted definitions before the exported
protocol wrappers. Closure table entries still name their lifted bodies. Helpers
with captured cells request the shared cell arena even without a function table.
Calls back to the async source entry remain forbidden throughout the module, and
helper traps stay terminal rather than entering JavaScript catches.

## Void expressions

`void operand` evaluates an admitted operand completely, including its GetValue,
effects and abrupt completion, then yields intrinsic Undefined. Its result is
false in predicates and becomes NaN through the existing explicit numeric
conversion paths. Discarding a void expression still evaluates the operand.
Closures preserve that result kind; async operands retain their reactions and
rejections. A source binding named `undefined` cannot change the result.

The expression cursor uses existing General values and the Undefined IR operation;
no emitter, IR schema or host ABI was added. Numeric bare-Undefined returns,
unsupported operand kinds/calls and source/resource limits retain their contracts.
The original `gap-void` Number-comparison source and fixed golden are now executed
unchanged. Corpus 67 has 1,799 numeric pairs and 915 rejections; six additional
primitive pairs bring that profile to 115 pairs. See the
[ECMAScript void semantics](https://tc39.es/ecma262/multipage/ecmascript-language-expressions.html#sec-void-operator).

## Nullish assignment

Mutable Number/General identifier cells now admit `??=`. The old value is loaded
once; non-nullish values skip RHS evaluation and the store, including false,
zero, negative zero and NaN. Null and Undefined select the RHS, then store and
return its exact primitive kind and payload. Captured/parameter cells, RHS writes
to the same cell, nested assignments and async suspension keep those snapshots.
An abrupt RHS completion performs no assignment store.

Number-only paths retain scalar storage; General joins keep the current explicit
numeric-conversion policy. Const and property targets and unrepresented operand
kinds remain outside this slice. Function targets use the same-signature contract
in [runtime closures](runtime-closures.md). The existing nullish predicate, typed
regions and stores suffice; no IR schema, emitter or host ABI changed. The original
`unsupported-compound-10` source and Number golden execute unchanged. Corpus 68
has 1,807 numeric pairs and 914 rejections; the primitive profile has 121 pairs.


Top-level numeric helper calls now evaluate ordinary surplus arguments in caller
order, preserving declared Number snapshots and discarding only surplus values.
Ignored primitive/function expressions still retain their effects and validation,
including waits in an async caller. Forward, recursive and entry-recursive calls
use their existing physical call ABI; only declared inputs are passed. Supplied
lists remain bounded to 1,000. Missing inputs, unsupported required argument kinds,
spread/optional calls and builtin argument rules remain separate limits. Explicit
call-site type arguments now erase under the direct-call contract below.
The exact former `direct-call-extra` source is promoted and pinned by SHA256;
`direct-call-missing` keeps its source with an accurate missing-input diagnostic.
Corpus 78 has 1,867 numeric pairs and 913 rejections; the primitive corpus has 175 pairs.


The five pristine unary Math intrinsics now evaluate surplus ordinary arguments
without changing their first-argument Number contract. The shared evaluator retains
that snapshot, discards later values after their effects/validation and applies the
existing unary IR operation. Async caller waits and rejection order are preserved;
there is no new IR operation, calling convention or dependency. Five exact former
extra-argument rejection sources are promoted and pinned by SHA256. Missing-input
diagnostics now say at least one Number argument; default-Undefined behavior and
primitive coercion remain separate work. Corpus 79 has 1,873 numeric pairs and
908 rejections; primitive coverage remains 175 pairs.

### Missing inputs to unary Math intrinsics

The five pristine unary Math calls return Number NaN when no argument is supplied.
The evaluator emits an existing Number constant; there is no source lookup of
`undefined` or `NaN`, new IR operation, emitter path or runtime ABI. The subsequent
primitive-input unit supplies explicit primitive conversion. Surplus argument
ordering and the existing namespace, patch, spread and width guards are unchanged.

Native JavaScript, Node-Wasm and Wasmtime oracles cover all five methods in both
Number and Value profiles, JS/erased TS, local `undefined`/`NaN` shadows, predicates,
discarded calls, nested calls and async job traces. Five exact former missing-input
rejection sources are promoted with their original hashes pinned by a Node test.
Corpus 80 has 1,879 numeric pairs and 903 rejections; primitive coverage remains
175 pairs.

### Primitive inputs to unary Math intrinsics

The five supported pristine unary Math intrinsics now reuse primitive arithmetic
operand lowering for a supplied first argument. Undefined converts to NaN, Null
to positive zero, Boolean to zero or one, and Number preserves its value. The
existing unary opcode then applies. General bindings and predicate operands use
the same conversion rules. The first converted Number is retained across surplus
argument writes and waits, even when those writes change the source binding's kind.
Conversion is pure for the admitted kinds; no effectful object conversion is claimed.

Eighty-one full-source cases compare JS/TS, Number/Value profiles and native JavaScript,
Node-Wasm and Wasmtime. Thirty async bodies check argument snapshots, resolution,
rejection and job ordering; an erased TypeScript example retains identical Wasm.
The seventeen original Boolean, Null, Undefined and predicate rejection sources now
execute unchanged and are pinned by SHA256. Unsupported String/object/BigInt/function
operands and the existing namespace and width guards remain rejected. This changes
one evaluator mode selection, with no IR operation, emitter, ABI or dependency change.
Corpus 81 has 1,897 numeric pairs, 175 primitive pairs and 886 rejections.

### Primitive operands to binary bitwise and shift operators

Binary `&`, `|`, `^`, `<<`, `>>` and `>>>` reuse the arithmetic operand evaluator's
ToNumber conversion for Undefined, Null, Boolean and Number. Existing IR bitwise
and shift operations retain their numeric ToInt32/ToUint32 and count-masking rules.
No emitter, integer operation, runtime ABI or dependency changes are required.
The left converted value is saved before RHS effects or waits. Conversion is pure
for the admitted primitive domain; String, object, BigInt and function operands
remain unsupported. Compound assignments and broader unary conversion are separate.

The maintained oracles compare 112 full-source cases in JS/TS, Number/Value profiles
and native JavaScript, Node-Wasm and Wasmtime. Thirty async bodies cover snapshots,
awaited primitive operands, rejections and job order; an erased TS example has
identical Wasm. Three old compiler Boolean guards and the exact runtime `a&true`
guard are promoted into positive tests while their other boundaries remain intact.

Corpus 82 promotes 32 exact former rejection sources, including two TS assertion
sources, and adds six General-binding snapshot pairs. Original source hashes are
pinned in the Node inventory test. It has 1,935 numeric pairs, 175 primitive pairs
and 854 rejections. The primitive ToNumber and existing numeric integer operations
are reused; the evaluator no longer treats binary bitwise operands as Number-only.

### Primitive operands to unary bitwise not

Unary `~` now shares the existing Arithmetic operand evaluator used by unary plus
and minus. Undefined, Null, Boolean and Number operands convert with ToNumber before
the unchanged BitNot operation. General bindings, calls, conditional/logical/sequence
results and awaited operands evaluate once. No new IR operation, emitter, runtime
ABI or dependency is required. Strings, objects, BigInts and functions stay guarded.

Twenty full-source cases compare Number/Value profiles, JS/TS and native JavaScript,
Node-Wasm and Wasmtime; six async bodies check effects, snapshots, rejections and
job ordering, with erased TS byte identity. Exact former compiler Boolean selection
guards and the runtime null-binding guard are retained as positives. Corpus 83
promotes `bit-not-null` and `bit-not-undefined` with exact original source hashes,
and adds the two exact compiler selection sources and a General snapshot pair.
It has 1,940 numeric pairs, 175 primitive pairs and 852 rejections.

### Primitive bitwise and shift compound assignments

`&=`, `|=`, `^=`, `<<=`, `>>=` and `>>>=` now reuse the arithmetic compound path
for represented Undefined, Null, Boolean and Number operands. Mutable Number and
General identifier targets capture their old value before evaluating the RHS once,
including RHS writes and waits. Existing integer operations compute a Number,
store it in the same target, and yield that result. General cells receive the
existing canonical Number packing. Conversion is pure for the admitted primitive
kinds; effectful object conversion is outside this contract. No IR, emitter,
runtime ABI or dependency change is needed.

One hundred and ten full-source cases compare JS/TS, Number/Value profiles and
native JS, Node-Wasm and Wasmtime. Thirty async bodies check saved left values, stored kind,
rejections without a store and job ordering; an erased TS example has identical
Wasm. Strict equality between the assignment result and stored General cell checks
that a Number kind is stored, and closure reads observe the new value. Const,
property, function and invalid binding targets and unsupported RHS kinds stay guarded.
The exact old compiler `a&=true; return a;` source is now positive coverage.

Corpus 84 promotes three exact former Boolean, Null and predicate RHS sources,
pins their original hashes and adds six General-cell snapshot pairs. It has 1,949
numeric pairs, 175 primitive pairs and 849 rejections. Plain assignment and other
operator admission remain unchanged.

### General closure argument IR

The private typed IR and backend now represent General closure parameters, using
the existing tag/f64 value layout in sixteen-byte argument entries. Number and
function entries remain eight bytes. Shared prefix offsets drive both caller
stores and callee loads, avoiding payload overlap when General values sit next
to other arguments. Exported entries and synchronous helpers retain Number parameters;
Predicate closure parameters remain invalid. The initial IR extension did not
change source input inference; named async primitive inputs now use the contract below.

Twenty mixed-frame IR variants execute against native JavaScript and Node-Wasm,
covering four primitive kinds, Number/General results, callbacks and captured
General parameters. A separate 1,000-General-argument module executes and 1,001
is rejected. Fresh artifacts are replayed in Wasmtime through the existing CLI.
No new dependency, host interface or arena-budget change is involved. Corpus 84
and its 1,949 numeric pairs, 175 primitive pairs and 849 rejections are unchanged.
See [the layout follow-up](adr/0014-backend-value-layout.md#general-closure-parameter-follow-up).

### Joined primitive closure result interfaces

Source-known constructors that share a runtime function value use a common General
result interface when one peer lacks a positive Number result proof. The same
constructor groups used for scalar input joins cover named bindings, immediate
calls, demanded callbacks and overlapping aliases. Existing General return pairs
carry Undefined, Null, Boolean or Number; Number bodies use ordinary packing.
Source-local Number proofs are retained separately, allowing proven Number calls
to convert the tagged completion for existing numeric uses. Mixed result calls
still require a value, predicate or explicit coercion position. No new IR operation,
backend layout, public host ABI, dependency or resource allowance is introduced.
JS/TS differential execution covers both engines, native JavaScript, captured
cells, ordered argument snapshots, numeric callers and async jobs. Function/primitive
signature mismatches and unrepresented String/object results remain guarded.
Constructor groups follow complete factory returns through the existing
eight-frame signature-query horizon, independently of source call demand. This
also admits unused nested factories whose corresponding leaves return Number or
another represented primitive, without evaluating dormant bodies. Shared
intermediate constructors and returned aliases retain the same bounded traversal.
Every source arrow seeds this query independently, so a lone unused factory may
return a conditional or logical choice of primitive-result functions without a
call first establishing their shared interface. Singleton seeds do not themselves
become shared ABI groups; ordinary generic identity specialization is preserved.

## Represented Promise equality in async source

The async identity domain supports strict/loose equality and inequality of
represented Promises, retaining both operands' effects and captured handles.
Comparison with currently supported General values is unequal; no completion or
opaque-ID numeric conversion substitutes for object identity. The primitive
return profiles and immediate snapshot domains retain their existing boundaries.
See [Promise equality](async.md#represented-promise-identity-equality) for coverage
and remaining String, snapshot and object-coercion gaps.

## Math intrinsic type arguments

Call-site TypeScript types on supported pristine Math methods are erased
in numeric, primitive and async profiles. The typed call emits the same Wasm bytes
as its JavaScript twin. Metadata does not perform value lookup, choose a method,
change conversion or default/surplus argument behavior, or add an effect or job.
This remains unvalidated type metadata, including misleading primitive claims,
unresolved names and type queries.

The five exact former generic-call exclusions now execute with their original
TS source hashes and explicit JS oracles. Maintained tests compare numeric and
primitive guest results with native JS, and cover async snapshots, private inputs,
represented Promise-to-Number conversion and argument failure. Signed zero,
fractions, NaN and infinities retain the existing comparison contract.

Type-only Math names do not shadow its value binding. Actual value shadows,
patches, unsupported methods, dynamic keys and iterables, unsupported payloads
and source limits retain their guards. Direct module helpers
and heap JSON calls erase call-site types under their separate contracts. No type
checker, IR, emitter, runtime ABI, dependency or budget changes are needed.

## Direct module-call type arguments

TypeScript call-site arguments on admitted numeric module helpers and recursive
entry calls erase without validation. `function id<T>(x:T):T { return x; }` followed
by `id<Missing>(a)` has the same guest bytes as its JavaScript twin. Unresolved
names, type queries, arbitrary type-argument counts and misleading claims cannot
create a runtime binding, infer a value kind or convert an ordinary input.

The existing helper signature still takes Numbers; caller arguments retain their
order, snapshots, surplus effects, failure and async jobs. Missing inputs, actual
non-Number values, shadowed/written function bindings, optional/spread calls and
source/argument limits retain their guards. Original declaration/type metadata
and the public numeric, primitive and async entry contracts are unchanged.

Three frozen numeric TS rejections are promoted with their exact source hashes.
Two now have full JS result oracles. The original unconditional entry recursion
is recorded in the existing termination-only primitive cases: JS/TS guest bytes
match and execution exhausts a guest fuel/stack budget, with no numeric JS result
comparison. The older General arithmetic recursion still requires fuel exhaustion;
its expectation is unchanged. Separate bounded recursion and argument-effect
examples execute against native JS, Node-Wasm and Wasmtime. The numeric rejection
inventory now has 841 records. No IR, runtime/frame ABI, dependency or limit
change is introduced.

## Named async primitive inputs

Named module async helpers now infer Number or General private inputs from
actual source calls, aliases and known forwarding. They admit represented
Undefined/Null/Boolean/Number values without trusting erased annotations.
Number-only input proofs remain available to synchronous helper calls; widened
inputs preserve primitive kinds, argument snapshots and captured cells in the
existing private layout. Named helpers also infer Promise and AsyncValue inputs
from represented constructors, aliases, forwarding and ordinary writes. These
retain raw identities and mixed primitive values until explicitly consumed.
See [the contract](async-named-helpers.md). Function, Error and broader heap
inputs remain separate work. No IR, emitter,
runtime ABI, dependency or limit changes.

## Function length reads

Static `.length` on admitted function values and immutable module declarations
now returns their ordinary source parameter count. Receivers retain effects,
ordered snapshots and failures; bodies stay dormant. Full callable signatures
and erased types do not become the count. Number/primitive/async entries share
this lowering. See [the contract and remaining reflection gaps](function-length.md).

## Optional TypeScript parameter markers

Supported entry functions, module helpers and local arrows erase parameter `?`
markers as metadata, just like parameter type annotations. The original formal
count and existing argument evaluation/binding rules are retained, including
function `length`, captures and calls through stored functions. Contradictory
annotations provide no runtime source-kind proof. The same erasure applies to
numeric, primitive-result, async and experimental heap-return compilation.

Optional markers alone do not add missing-argument calls. Entry
exports admit at most two ordinary parameters with the existing two-Number ABI.
Defaults, rest, destructuring, decorators and parameter properties retain
their profile contracts. The original annotated sources are retained in the positive
corpus and paired with independent JavaScript references; typed and plain
artifacts are compared byte-for-byte.

## TypeScript this parameters

A leading TypeScript `this: Type` parameter erases on otherwise admitted module
function declarations, including numeric/primitive entries and helpers, async
entries and helpers, and the experimental heap entry. Oxc stores it separately
from ordinary parameters. It consumes no runtime argument, does not contribute
to function `.length`, and does not alter defaults or `.call` argument evaluation.
Its type is unvalidated metadata, including unresolved names and type queries,
as described by the [TypeScript function handbook](https://www.typescriptlang.org/docs/handbook/2/functions.html#declaring-this-in-a-function).

Entry `.length` reflects its zero, one or two declared ordinary parameters while
the host ABI retains two Number inputs. Aliases and callback inputs use the same
source-origin proof; alternatives with different source lengths remain rejected
until dynamic function-length reflection is supported.

Actual `this` expressions remain unsupported. Ordinary parameter limits,
rest/destructuring/default admission and original source-byte budgets are
unchanged. Three exact former TS rejection sources now execute as paired
JavaScript/TypeScript programs with pinned source hashes in
[`this-parameters.mjs`](../tests/compatibility/this-parameters.mjs).

## Omitted arguments to synchronous helpers and closures

Ordinary synchronous named helpers and statically known local arrows accept
fewer actual arguments than formals. Runtime-selected synchronous closures also
accept omitted trailing inputs when their complete signature supplies General
or boxed primitive slots. This includes mutable bindings, conditional callees,
known object/array fields and returned functions. The callee snapshot is taken
before supplied argument effects; missing inputs are filled only afterward.
Each omitted trailing input receives canonical Undefined in a boxed private
parameter slot after supplied arguments have evaluated. The existing `.call`
projection retains its receiver-expression effects and argument offset. Supplied
extra arguments still evaluate in order. Signature inference and original-source
origin/storage facts include the omitted value; Number-only assumptions must not
replace it with NaN. Numeric operations apply their existing explicit coercion,
while typeof, equality, defaults and primitive returns retain the Undefined tag.

Asynchronous helpers/arrows and Promise-valued closure wrappers retain their
existing missing-argument guards. Required callback and Promise signatures
retain their checks. Checked, statically known factory-created local closures
route managed results through the same consumers as other managed expressions:
primitive-result exports preserve Undefined/Null/Boolean/Number tags, while
String and object/array consumers retain references. This uses checked local
closure metadata even when the original-source call graph has no result fact;
unchecked definitions and asynchronous closures still require their own checks.
The public numeric interface still requires a proven numeric return; use the existing primitive-result profile for Undefined
results. This does not add parameter defaults, rest, destructuring or arguments
objects. Declared/supplied parameter budgets and source-depth limits are unchanged.

## Bare returns in represented result profiles

A bare `return;` produces canonical Undefined when the checked function result
uses General, managed primitive or raw async value storage. Synchronous
primitive-result exports can use this directly, including early returns,
lexical blocks, loops and finalizer overrides. A local binding named `undefined`
does not change the result. Private helpers with compatible inferred signatures
use the same operation; explicit numeric conversion still controls coercion.
Number-only exports continue to reject bare returns. Unreachable source is still validated.

## Normal completion of primitive-result exports

A synchronous primitive-result `run` export that reaches its closing brace now
returns canonical Undefined, including an empty body or an unselected conditional
return. Existing completion tracking appends the result only on normal paths;
early returns, loop exits, caught throws and finalizer overrides keep their own
control flow and effects. A shadowed `undefined` binding does not change this
result. Number-only exports and private helper signature inference retain their
existing completion checks, and unsupported source is still validated even after
a return.

Private synchronous helpers with no value-returning statements also complete
with canonical Undefined when they reach the end of their body. Empty bodies,
side effects, bare early returns and normal finalizers use the represented
General/managed result lanes; explicit numeric coercion converts that Undefined
to NaN after the helper's effects. Return-origin inference records this completion
rather than treating an empty set of returns as proof of a Number result. A
nested arrow's return does not count as its creator's return. Each helper still requires a compatible represented result interface, and
numeric exports cannot directly return Undefined.

Synchronous helper tails composed of blocks and `if` statements can now retain
both an explicit primitive result and implicit Undefined. An `if` without an
`else` supplies the normal completion alternative; nested tail blocks and
conditional branches use the same finite source query. General/managed return
interfaces preserve both tags, and explicit numeric coercion produces NaN on
the Undefined path. Exhaustive numeric helpers retain their Number interface.
Loop, switch and try/finally completions use the analysis described below.

Private helper normal completion is now analyzed across sequences, loops,
switch entries and fallthrough, catches and finalizers using the same completion
algebra as region lowering. Zero-iteration and break/continue exits retain an
Undefined alternative; exhaustive do-loops, switches and return-preserving
finalizers keep their numeric interface. The analysis visits statements on a
heap worklist, does not inspect nested function bodies, and does not execute or
admit expressions. Ordinary lowering still validates source, escaping throws,
result profiles and source/stack budgets independently.


## Primitive literal defaults on private synchronous helpers

Ordinary private named synchronous helpers accept Number (including signed
numeric literals), Boolean, null, unshadowed `undefined`, and String constant
parameter defaults. Omitted inputs and actual Undefined select the fallback;
null, false, zero, signed zero and NaN retain their original values. Each
activation selects defaults into its own managed parameter cells before the body,
so subsequent writes and closure captures see the initialized value. Supplied and
surplus arguments still execute once, from left to right, before the call.
Type annotations remain erased metadata. Numeric exports require the usual
positive Number proof or explicit conversion after a helper result.

The callable ABI keeps all declared parameters; `function.length` counts only
parameters preceding the first default. Reflected runtime selections must prove
one uniform source length. Public entry defaults, defaults on asynchronous
functions, expressions/references with
effects, rest and destructured parameters retain explicit guards. This first
subset does not evaluate parameter expressions or expose body bindings to
initializers. The exact former `direct-call-helper-default` rejection is now an
unchanged positive fixture in corpus 142; 798 rejections remain.


Synchronous local arrows now accept the same primitive literal defaults, including
inline calls, captured parameters, known aliases and emitted runtime closures in
own fields. Each path uses the same lazy selection; emitted callees initialize
actual parameter slots before entering the body. A factory may capture a defaulted
creator parameter. Reflected arrow lengths use the first default's position,
while calls keep the complete declared signature. TS optional markers and
annotations still erase around the initializer.

Supported defaults on synchronous helpers and arrows also work in async-entry
modules. Their existing lazy initialization runs within the synchronous call,
after all supplied arguments have executed. Callers may await before, between or
after calls without changing omitted/Undefined selection, initialized earlier
parameters, captured cells, reference identity or `function.length`. Pure
numeric, String, selection and own-property defaults retain the same source
proofs. `async-suspension/sync_defaults.rs` compares the returned values and
reaction order with native JavaScript and the Node-Wasm and Wasmtime hosts.

Async arrows retain their default guards, as do
other expression/effectful defaults, destructured/rest parameters, mixed reflected
lengths and the existing missing-input guard on typed callback calls. A checked
callback can pass explicit Undefined to select a default. Existing runtime factory
result-signature limits remain. Corpus 143 adds nine numeric arrow-default pairs;
all 798 retained rejection cases still require their original diagnostics.


## Function-scoped identifier var bindings

Synchronous entries, private helpers and local arrows accept ordinary identifier
`var` declarations. Each activation creates its function-owned mutable cells before
body execution and initializes new cells to canonical Undefined. Initializers write
those cells in source order; bare declarations and redeclarations do not reset them.
Block declarations retain function scope. Traditional `for (var ...)` heads share
the same cell across iterations and closures. Existing assignment iteration heads
can write an already hoisted cell.

A same-symbol parameter redeclaration reuses the parameter cell. With non-simple
literal-default parameters, a distinct body binding starts with a copy of the
selected parameter value. New cells retain primitive/String, object and array
identity and value snapshots. Primitive numeric updates preserve postfix values
and perform existing primitive numeric conversion. Type annotations remain erased.
Numeric exports require a positive Number proof: source-dominating initialization
may remove the initial Undefined alternative, while all represented writes,
including captures, contribute to the result. Unknown write forms disable that
refinement.

Async functions, pattern declarations, function-valued var initializers,
catch-parameter name collisions retain
explicit guards. Lexical TDZ/collision checks, unreachable-tail rejection and
source/local/stack budgets remain in force. This does not add general callable
storage or dynamic property access. Corpus 144 preserves the four exact former
var rejection sources as positives, with 799 source-bound rejections remaining.

Synchronous helpers and arrows also retain their function-owned `var` cells when
the module entry or an enclosing caller is async. Calls before and after awaits
preserve hoisted Undefined, parameter aliases, redeclarations, iteration bindings
and captured state. The nearest function owns the cell; `var` inside an actual
async function or arrow remains guarded. Proven primitive helper results preserve
their tags through the existing primitive Promise-result carrier; String and
reference-valued Promise results retain their guards. Compiler guards and
`async-suspension/module_primitive_results.rs` cover this composition, including
native JS, Node-Wasm and Wasmtime values and settlement timing.


Synchronous identifier `for (var item of source)` heads assign their function's
hoisted cell, rather than creating a lexical cell per iteration. The RHS runs once
before visits; empty sources preserve the prior value or initial Undefined. Array
holes, live length, String code-point iteration and abrupt body control retain the
existing intrinsic iteration behavior. Parameter aliases widen at activation entry
before any body-created captures. Non-simple parameter body cells remain distinct.

Origin analysis includes iteration writes and preserves the zero-visit alternative;
an earlier Number initializer cannot hide later nullish/container values. Mixed or
possibly Undefined results need the existing explicit projection/conversion proof.
Var pattern heads, general iterables and async var remain guarded. Corpus
145 promotes the exact original var-for-of rejection with its source hash; 798
source-bound rejections remain. No new APIs or host calls are introduced.


Identifier `for (var key in source)` heads now assign the same function-scoped
cell for every visited own String key. Existing key ordering, initial enumeration
snapshots and deleted-key presence checks apply before assigning the head. Empty
Object/Array/String/Number enumeration preserves its prior value; captures share
later assignments. Parameter aliases widen before body-created captures, and
helpers/defaulted arrows transport key results through managed signatures.

The zero-visit alternative and String writes remain in source-kind unions. Direct
numeric/primitive exports or specialized projections still require their existing
proof; strict observations can compare the resulting key without inventing a
Number or container kind. Pattern declarations, async var, catch-name collisions
and unproven receivers remain guarded. Corpus 146 executes the exact former
var-for-in rejection and retains its hash; 797 source-bound rejections remain.


Private synchronous helper/arrow defaults also accept unshadowed `Infinity` and
`NaN`, including numeric signs, and `void` applied to admitted primitive constants
such as `void 0` or `void null`. Folding follows unary order on a bounded heap
worklist. A shadowed intrinsic, unresolved name, parameter reference, call,
assignment or object expression is still rejected even beneath `void`; discarded
values never suppress source admission or default-parameter TDZ checks. Numeric
unary operators retain their Number-constant operand restriction. Actual Undefined
alone selects defaults; supplied null, false, signed zero and NaN retain their
values. Existing public/async/default-scope guards and callable lengths remain.


Synchronous var Object/Array destructuring declarations now write pre-hoisted
function cells through the existing ordered pattern evaluator. Defaults, nested
selection and rest preserve their existing source-kind checks and execution order;
var redeclarations write existing cells and captures keep the same storage.
Parameter aliases widen before body-created captures, including separate body
bindings for non-simple parameters. Pre-declaration reads and self defaults can
observe Undefined; lexical TDZ checks remain unchanged. Post-declaration proofs
use selected leaf origins, including every duplicate binding occurrence, rather
than the complete source object. Unknown writes disable refinement.

Unproven var pattern receivers, async var, callable initializers and catch-name
collisions remain guarded. Source limits count all pattern names, with the same
128/129 small-stack boundary. Corpus 147 preserves the exact former pattern
rejection as a positive and retains a source-bound iteration-pattern guard. No
standard-library, browser or Node API is added.


Synchronous var Array/Object for-of patterns now select proven container elements
through the existing pattern evaluator and write the function's hoisted cells on
each visit. Captures share later iterations, including parameter aliases and
emitted closures; lexical for-of patterns still create per-iteration bindings.
Defaults and nested selections keep source order, while rest creates fresh values.
Zero visits preserve the previous values or initial Undefined. Loop writes widen
all aliases and suppress initializer-only Number refinements.

The iterable and selected container kinds must remain source-proven. Async var,
general iterables and unproven selected receivers stay guarded.
Corpus 148 executes the exact former var iteration-pattern rejection with its hash
and retains a separate for-in Array pattern guard until corpus 151 promotes it. No API or host import is added.


Object binding declarations now accept source-proven primitive Strings for static
`length` and canonical unsigned numeric property keys, including nested String
receivers. Selection reads UTF-16 length/code units through existing String IR;
out-of-range indices select Undefined and ordered defaults remain lazy. The RHS is
saved once, so default-side rebinding cannot change later fields. Const/let/var
storage, captures, annotations and source limits retain their existing contracts.
Member-origin analysis records Number for length and String-or-Undefined for an
index; specialized projections and primitive exports still need their usual proof.

String object rest, dynamic/noncanonical keys, inherited members, mixed/nullish
receivers retain guards. This is language
binding support; no standard-library API or host import is added. Corpus 149
retains the exact former empty-String runtime rejection as an executed positive.

For-in declaration heads also admit object binding patterns over enumerated
String keys. Static length and canonical numeric selections, nested String
patterns and ordered defaults use the same planner as declarations. The own-key
presence check precedes the complete binding plan, so deleting a future key skips
its defaults and cell assignments. Const/let patterns allocate fresh lexical
cells per visit; var patterns assign their hoisted shared cells, including
parameter aliases and captures. Zero visits preserve initial values or Undefined.
Key origins are String independently of the enumerated values, and every var
pattern leaf participates in iteration-write widening. String object
rest, dynamic/inherited keys and unsupported receiver kinds retain guards.
Number receivers still enumerate no keys, regardless of erased TS annotations.


Array binding patterns now consume source-proven primitive Strings through the
existing intrinsic code-point-to-Array operation. A saved String is immutable and
has no user iterator hooks in this admitted domain, so materializing its complete
code-point sequence before the ordered binding plan preserves selection/default
behavior. This creates a private temporary Array proportional to the String's
code-point count. Elisions consume code points, unmatched positions select
Undefined, and rest makes a fresh Array; paired and lone surrogates match String
iteration. Object patterns continue to select UTF-16 properties instead.

Const/let/var declarations, nested patterns with proven String receivers, for-in
String-key patterns and for-of selected String patterns use the same planner.
Receiver rebinding in a default cannot change the saved source. Lexical TDZ,
source limits, var-cell aliases/captures, conservative kind proofs and primitive
export restrictions remain enforced. String object rest, unknown/mixed receivers,
custom iterables and nested/member assignment targets remain guarded. Corpus 151
preserves six exact former rejection sources, including var-guard-in-pattern,
as executed positives; the other 796 rejection sources remain tracked.


## Defaults that copy earlier parameters

Synchronous private helpers and local arrows also accept a bare identifier
default that resolves to an earlier ordinary parameter in the same parameter
list, including erased type/parenthesis wrappers. Initialization order follows
parameter order: a chain such as `f(x=3,y=x,z=y)` reads the already-selected
previous values. The load occurs only in the Undefined fallback branch, after
all supplied/surplus call arguments have run. Inline and emitted callees share
this selection; supported primitives preserve tags and Number bits, and managed
Object/Array references preserve identity. Reflection still stops at the first
default, and body var copies/redeclarations initialize afterward.

Resolved symbols, not names or annotations, prove the earlier parameter. Names
such as undefined, Infinity and NaN therefore refer to preceding parameters when
shadowed there. Self/later parameters, body locals, outer captures, effectful or
coercing expressions, unsupported function/promise lanes, public entry defaults
and async defaults remain guarded. This does not add general default-expression
execution. Wrapper depth 128/129 is checked on a 2 MiB native stack. Corpus 152
adds eighteen JS/TS pairs, preserving three exact former compiler guard sources
and their hashes; all 796 retained negative sources stay in the inventory.


## Array destructuring assignment from Strings

Flat Array assignment patterns with existing mutable identifier targets now admit
source-proven Strings, including elisions, ordered lazy defaults and identifier
rest. The selection cursor consumes a private code-point Array made from the
saved String; the assignment expression separately retains the original String.
Its value, identity-by-String-equality and truthiness therefore follow the RHS,
including false for an empty String. It must not expose or test the truthiness of
the temporary Array. Pair/lone surrogate selection matches intrinsic iteration.

Each source executes once. Default-side rebinding preserves the saved source,
rest Arrays are fresh, and captures observe writes to the original cells. The
existing suspension path retains both the source and copied selections across
admitted awaits. Materialization has the same complete-String allocation cost as
String binding patterns. String object rest, nested/member assignment
targets, immutable/uninitialized targets, unproven/mixed RHS kinds and unsafe
specialized projections remain guarded; annotations cannot supply the proof.
Corpus 153 adds thirteen JS/TS pairs; all 796 negative fixtures remain retained.


Flat object destructuring assignments now select static length and canonical
unsigned numeric properties from proven Strings into mutable identifier cells.
Length is Number; numeric indices select individual UTF-16 code units or Undefined.
Defaults remain lazy and ordered, and the saved original String supplies later
properties even if a default rebinds the source. The expression returns that String
and uses its truthiness, including false for an empty String. No code-point Array
is allocated for property selection. Captures and supported awaits keep the same
saved-source contract. String object rest, dynamic/noncanonical/inherited keys,
nested/member targets, immutable/uninitialized cells and unproven/mixed receivers
retain guards; annotations cannot justify specialized loads. Corpus 154 adds ten
JS/TS pairs while retaining all 796 negative sources.


Private synchronous helper/arrow defaults now fold binary addition, subtraction,
multiplication, division and remainder when both operands are proven Number
constants. Nesting composes with signed constants, unshadowed Infinity/NaN,
pristine Math and Number constants, erased wrappers and pure void.
Constant defaults also fold bitwise complement, AND, OR, XOR and the three shifts
with JavaScript integer conversion and five-bit shift counts.
The evaluator uses a bounded heap worklist and validates
every operand, including beneath void. It preserves IEEE Number behavior for
signed zero, infinities and NaN, without evaluating runtime effects. Only Undefined
selects the result; supplied primitive tags and existing callable/capture rules
remain unchanged. Self/later/outer reads, binary arithmetic on earlier parameters,
shadowed globals, calls, String/Boolean/null coercions and exponentiation retain
guards. Source depth 128/129 is exercised on a 2 MiB stack. Corpus 155 retains two
exact former compiler rejection sources with their hashes as executed positives
and adds fourteen pairs. All 796 retained negative sources stay in the inventory.


Earlier-parameter defaults now admit bounded unary chains of void, logical !,
unary + and unary -. Resolved symbols still prove that the referenced parameter
was initialized earlier in the same list. Each fallback loads the saved parameter
only after supplied arguments have completed. Void produces Undefined; logical !
uses managed truthiness, including Strings/Objects/Arrays. Numeric signs require
proof of the supported Number/Boolean/null/Undefined domain before conversion;
String/reference numeric coercion stays guarded. A preceding void or ! establishes
its own primitive result, so chains such as +void x or +!!x are safe even when x
is a represented reference. Source checks do not disappear beneath void.

Inline and emitted calls preserve tags, Number bits, captured values and default
laziness. Self/later parameters, outer/body scope reads, effects, unsupported value
lanes and public/async defaults retain guards. Unary depth 128/129 is exercised on
a 2 MiB native stack. Corpus 156 adds fifteen differential pairs and freezes the
exact former unary-plus compiler guard as a positive; all 796 negatives remain.


Ordinary call arguments now support spread of a hole-free Array literal through
parentheses and erased TypeScript wrappers, including nested literal spreads,
empty spreads and mixed ordinary arguments. A heap worklist borrows each original
element expression in source order without rewriting the AST. The admitted fresh
literal iterator has no user hooks; its temporary allocation can be elided. Kind,
callback, default/omission and signature planning use the same expanded view as
evaluation. Callee snapshots precede argument effects, surplus arguments still
execute, and supported awaits retain saved inputs. Existing primitive/reference
and callback calling-lane restrictions still apply.

The expanded argument limit is 1000; traversal and expression evaluation retain
source depth budgets. Synchronous named helpers, local/emitted arrows, represented
stored functions and .call with an ordinary explicit thisArg use this view.
Opaque Array/String spreads, elisions, spread thisArg, general iterators and
unsupported callable forms remain guarded. Intrinsic, standard-library and host
API calls retain their existing raw argument admission. Tests cover bounds on a
2 MiB native stack, reference identity, callback inputs, effects and suspension.
Corpus 157 adds sixteen JS/TS differential pairs and freezes the two exact former
compiler spread guards as executed positives; all 796 inventory negatives remain.


Mixed Array literals now accept fixed Array-literal spread operands through
parentheses and erased wrappers. A bounded heap worklist projects original source
elements into final positions, without AST rewriting or new IR operations.
Multiple, nested and empty literal spreads preserve evaluation order and shallow
reference identity. Elisions in the outer literal stay holes; elisions consumed by
a spread create explicit own Undefined entries, as Array iteration requires.
Saved construction state survives supported awaits and abrupt completion.

Representation and stored-member origin planning consume the same fixed-position
projection, so Number/String/function facts follow expanded positions and remain
subject to later mutations. Unknown mixed spread width never proves a position.
Existing source depth/size limits still apply and depth rejection is exercised on
a 2 MiB native stack. Mixed dynamic Array/String/other iterable operands retain
guards; the existing single-spread Array/String copy path is unchanged. Corpus
158 adds thirteen JS/TS pairs, including the exact former runtime rejection
source with a frozen hash; all 796 compatibility negatives remain.


Debugger statements are now admitted in represented function bodies as normal,
effect-free completion when no debugger facility is attached, matching the
execution environment. They pass through the ordinary source statement budget
and do not emit an IR operation. Helpers, arrows, loops, branches, exception
cleanup and supported async bodies retain their existing completion behavior.
This adds statement syntax support, without a debugger/host API. Corpus 159 adds
eight JS/TS pairs; all 796 compatibility negatives remain.


Delete now admits runtime numeric property keys proven unsigned by an original
unsigned right-shift (>>>) result. Parentheses/erased wrappers, sequence tails,
plain assignment results and conditional results whose two arms prove unsigned
compose through a bounded heap traversal. A bitwise AND with a literal integer mask from 0 through 0x7fffffff
on either side also proves the result unsigned. This allows ring-buffer reads
such as `slots[cursor & 255]`, writes, and computed destructuring through the
same key path. The ordinary evaluator still checks
all operands and effects. A simple `const` initialized with a proven unsigned
expression or a uint32 integer literal retains the proof at subsequent reads,
including through further const aliases. A lexical `let` with no writes to
its resolved binding has the same property. A write in a closure,
destructuring assignment, or iteration head disqualifies that initializer
proof. The initializer executes once per declaration evaluation.
Array and String literals, and unreassigned aliases of those receivers, also supply an
unsigned `.length` or `["length"]`. Each read observes the current length, so
`xs[xs.length] = value` snapshots the append position before RHS effects.
A single `let` counter with an unsigned initializer can index a counted loop:
`for (let i = 0; i < xs.length; i++) dst[i] = xs[i]`. The strict upper bound
must also be proven unsigned and the header increment must be the counter's
only write, including in closures. The test still reads the live upper bound
on every iteration. Descending loops can start at `xs.length - 1` with
`i >= 0; --i`, or start at `xs.length` and test `i-- > 0`. The body sees
only the indices visited, including zero when present. Empty arrays skip the
body. Header steps may also use `i += 1`, `i -= 1`, `i = i + 1`, or
`i = i - 1` in the matching direction. The assignment form must read and
write the same loop binding. Annotations and opaque helper results do not
prove the range. Existing source depth/size limits still apply.

Objects, dictionaries and Arrays evaluate and save the receiver before the key.
ManagedKey::Uint32 explicitly means the decimal property key of ToUint32(input);
the verifier requires a visible Number snapshot, and emission reuses the existing
integer conversion and decimal formatter. This key cannot name non-configurable
Array length. The upper value 4294967295 remains a named property, while
4294967294 is the largest Array index. Deletion preserves length, order, aliases
and supported suspension. Member-kind planning conservatively invalidates any
possibly deleted field/index, including reads through aliases.

Arbitrary runtime Array Number/String keys, signed shifts, unsupported receivers,
optional chains and deletion of non-configurable length retain guards. No public
standard-library or host API is added. Corpus 160 adds twelve JS/TS differential
pairs; all 796 retained compatibility negatives remain.


The in operator now accepts the same source-proven unsigned runtime keys as
delete. Its shared >>> range proof composes through erased/parenthesized wrappers,
sequence tails, plain assignments and conditional results. The cursor evaluates
and captures the left key value before evaluating the right receiver, including
supported awaits and abrupt completion. Arrays distinguish holes from own
Undefined entries; objects and dictionaries use their actual own-property table.

Uint32 decimal names cannot denote any inherited property on the represented
pristine Object/Array prototypes, so the existing own-presence IR path is valid,
including mixed ordinary/null-prototype receiver alternatives. Existing String
and literal inherited-name handling remains unchanged. The normalized key carrier
and formatter from unsigned delete are reused without new IR operations or host
calls. Arbitrary numeric/coercive keys and non-object/prototype guards remain;
type annotations cannot establish the range. Corpus 161 adds twelve JS/TS pairs;
all 796 retained compatibility negatives remain.


Computed object-literal data keys now accept original source-proven unsigned >>>
results through the same wrappers, sequence/assignment tails and conditional
forms as delete/in. Key expressions execute before their value expressions,
with immutable Number snapshots retained across rebindings and supported awaits.
The existing dynamic own-definition operation now uses the shared ManagedKey
carrier, preserving String/dictionary definitions while adding Uint32 keys without
new IR operations. Integer conversion and decimal formatting reuse the existing
helpers; the generic literal carrier also retains bounded large-key emission.

Definitions preserve final duplicate-key values, shallow reference identity and
ECMAScript integer-index versus insertion ordering, including the 4294967294 /
4294967295 boundary. Existing conservative unknown-key member proofs remain;
ordinary Number aliases, signed/coercive keys, accessors/methods and unsupported
operands retain guards. Annotations cannot establish unsigned range. Corpus 162
adds twelve JS/TS differential pairs; all 796 compatibility negatives remain.


Plain property assignment now accepts source-proven unsigned >>> runtime keys on
represented objects, dictionaries and Arrays. The source cursor saves receiver
and key before evaluating the RHS, including rebindings, supported awaits and
abrupt completion. The expression returns the exact saved RHS primitive bits/tag
or reference. Existing unknown-key mutation facts conservatively invalidate
possibly overwritten fields and indices through aliases.

The shared dynamic own-definition operation now admits Array receivers only when
the key excludes non-configurable length; Uint32 names satisfy that proof. Array
writes reuse the existing sparse setter and extend length for actual indices.
4294967294 is the last index; 4294967295 stays a named property and does not grow
length. Ordinary object/dictionary writes retain existing own-entry semantics.
The IR verifier checks receiver/key/value visibility/types and rejects runtime
String/length keys for this Array path. No new IR operation or host API is added.

Unknown/coercive numeric keys, unsupported runtime String targets and compound or
logical updates retain guards. Annotations cannot prove key range or receiver
kind. Corpus 163 adds twelve JS/TS pairs with all 796 compatibility negatives
retained.


Runtime property reads now accept original source-proven unsigned >>> keys on
represented objects, dictionaries and Arrays, using the same bounded proof forms
as writes/delete/in. The receiver is captured before key effects and supported
awaits. Reads preserve actual own values, primitive tags, Number bits and reference
identity; holes and missing properties yield Undefined. Numeric decimal names do
not select inherited properties in the represented pristine realm. The maximum
uint32 remains a named property, distinct from the last Array index.

The shared dynamic read operation uses ManagedKey without adding an IR operation;
Array receivers require the Uint32 carrier. Kind planning conservatively includes
all possible own initializers/writes and an absent-value alternative, preserving
alias mutation guards. Arbitrary runtime keys, unsupported receivers/coercions and
unproven narrow projections remain guarded; annotations cannot prove unsigned
range. Corpus 164 adds twelve JS/TS pairs and retains all 796 negative sources.


Logical property assignments &&=, ||= and ??= now accept original source-proven
unsigned >>> runtime keys on represented objects, dictionaries and Arrays. The
receiver, key and old value are captured once, before the conditional RHS.
Short-circuiting skips both RHS effects and the store, preserving exact old/RHS
primitive tags, Number bits and references. A skipped missing Array slot remains
a hole; selected index writes use existing length growth and uint32 boundary
semantics. Supported awaits preserve targets/keys and abrupt completion performs
no final assignment. Existing String dictionary behavior stays unchanged.

The existing source cursor, structured If and dynamic own-read/write operations
supply the behavior without new IR operations or host APIs. Arbitrary keys,
unsupported receivers/coercions and invalidated narrow field projections remain
guarded. Annotations cannot prove unsigned range. Corpus 165 adds twelve JS/TS
pairs; all 796 retained compatibility negatives remain.
