# Synchronous source errors

The numeric, primitive-return and A1 service profiles support synchronous
`try/catch`, `try/finally`, `try/catch/finally` and primitive `throw`. A caller
can catch a reason from a named helper, an inlined arrow or a runtime closure.
The exported `run` signature is unchanged.

```js
function check(x, y) {
  if (x < 0) throw y;
  return x;
}

export function run(a, b) {
  try {
    return check(a, b) + 1;
  } catch (reason) {
    return 7 + (+reason);
  }
}
```

## Completion and bindings

The operand is evaluated once before control transfers. Undefined, null,
Boolean and Number reasons keep their original kind and Number bits. The
handler runs only for a source throw; normal flow, returns and unlabelled
break/continue bypass it. A throw in a handler belongs to an enclosing protected
body, so a handler never catches its own rethrow.

A catch identifier is a fresh mutable lexical binding on each dynamic handler
entry. Closures from different entries retain distinct cells, while closures
from one entry observe writes to their shared cell. An omitted catch binding
also works. Existing lexical shadowing, TDZ, statement/local and depth budgets
still apply. Statements after a guaranteed abrupt completion remain rejected.

## Calls and handlers

A direct-module pass walks verified regions and propagates possible throws
through calls without an intervening handler. Recursive calls use the same
worklist. A call in a catch handler can throw to an outer handler. A finalizer
runs before propagation continues. Inline bodies retain their own return
destination and inherit the surrounding throw destination.

When a private callee may throw, the caller checks a pair of Wasm results
before using the ordinary result. The pair carries the primitive reason on a
throw. Both the pair and pending cleanup values belong to the activation.
[ADR 0024](adr/0024-synchronous-call-results.md) describes the layout and cost.

The compiler still needs to rule out an escape from `run`. It groups indirect
targets by logical signature, so two unrelated closures of the same signature
can require a catch even when only one can throw. The analysis treats a
finalizer as a potential propagation path even if it always returns.
Managed String, object, function and Promise reasons, catch patterns and labels
remain outside this implementation. Async modules keep
[their existing completion and reaction behavior](async-throw.md), including
the local catch requirement for their synchronous helpers.

## Synchronous cleanup

A normally completing finalizer preserves the pending normal, return, throw,
break or continue completion. Its own abrupt completion replaces that pending
completion. Return and throw operands are evaluated and copied before cleanup,
so mutation of their source bindings cannot change the saved value. The
nearest lexical loop destination is retained through cleanup; loops and
catches inside cleanup keep their own destinations.

The synchronous path uses one emitted finalizer body and a private completion
discriminator reset on every entry. Protected-body returns branch to cleanup;
finalizer returns bypass the rest of cleanup. Both use the existing node return
continuation. The saved values retain their ordinary private result layout;
there is no new public return tag, runtime import, queue or persistent frame
lane. The [design record](adr/0021-synchronous-finally-completions.md) describes
the routing and alternatives.

An async finalizer keeps its existing raw return capture and delayed
Promise resolution or adoption.

## Host failures and application composition

Host fuel exhaustion, Wasm traps and capability-provider failures remain
terminal host outcomes. They do not become source throw values or enter a
source catch or run source cleanup. The A1 composition fixture chooses a fallback service action
after a primitive policy failure, and separately verifies that provider denial
inside the protected body remains a denial with one attempted call and no
state transition. Cleanup fixtures compare the returned snapshot separately
from the service state changed during cleanup. Provider denial inside either
the protected body or cleanup remains terminal. No application service or
browser interface changes.

## Executable evidence

[`sync-catch.rs`](../crates/grunkalunka-runtime/tests/sync-catch.rs) compares
original JavaScript with the exact compiled bytes in Node-Wasm and Wasmtime.
It covers all four primitive kinds, Number bits, ordered effects, nested
handlers, rethrows, loop exits, returns, fresh captured cells and helper/closure
composition. Erased TypeScript twins retain the same artifact. Boundary probes
exercise 128 source locals and admitted/just-rejected nested handlers on a
2 MiB native stack. Direct IR tests separately check scope, reason types,
function boundaries and deeply nested iterative routing.

[`compiled-values.rs`](../crates/grunkalunka-runtime/tests/compiled-values.rs)
checks caller-visible reason tags and Number bits on the fast PR path.
The async suspension suite invokes synchronous helpers and retained catch
closures across awaits. [`a1_ui_import.rs`](../crates/grunkalunka-runtime/tests/a1_ui_import.rs)
compares provider arguments, state and results with the actual Rust/WIT service.
These are ordinary canonical Cargo suites; no separate workflow is required.

[`sync-finally.rs`](../crates/grunkalunka-runtime/tests/sync-finally.rs) checks
pending completions, cleanup overrides, snapshots, nested handlers/loops,
closures, private result representations, erased TS, source budgets and terminal
fuel failures. Its async companion checks ordinary cleanup inside helpers and
atomic settlement bodies. Direct IR tests cover typed capture visibility,
return continuations, one emitted cleanup body and bounded native-stack walks.

The exact original `gap-catch` source moves to
[`sync-catch.mjs`](../tests/compatibility/sync-catch.mjs) in the ordinary numeric
corpus, with its original source hash, independent oracle and `(4, 2) -> 6`
golden preserved by the inventory tests. The original `gap-finally-return` and
`continue-finally-remains` sources likewise move unchanged to
[`sync-finally.mjs`](../tests/compatibility/sync-finally.mjs), with their source
hashes and Number oracles retained. The latter's loop is unselected, so the
separate taken-loop fixtures establish runtime cleanup/continue behavior.
Other rejection sources and hashes remain unchanged. These promotions do not
establish general exception conformance.

The semantic reference is ECMAScript's
[throw evaluation](https://tc39.es/ecma262/multipage/ecmascript-language-statements-and-declarations.html#sec-throw-statement-runtime-semantics-evaluation)
and [try/catch evaluation](https://tc39.es/ecma262/multipage/ecmascript-language-statements-and-declarations.html#sec-try-statement-runtime-semantics-evaluation).
