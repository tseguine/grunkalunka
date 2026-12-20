# ADR 0024: Private synchronous call results for primitive throws

Date: 2026-12-20

Status: proposed

## Context

Moving a throw from a protected block into a helper used to lose access to
the caller's catch. The direct emitter already knows how to save a primitive
reason through cleanup. A separately emitted callee needs a way to send that
reason back while preserving the existing numeric and primitive entry types.

## Decision

Append two Wasm results, `i32 f64`, to a private call that can propagate a
throw. On normal return the pair is `(-1, 0)`. On a throw the ordinary result
lanes are zero or null and the pair is the existing General tag and payload.
The caller tests the tag before casting or consuming the ordinary result.
An exceptional branch discards the ordinary lanes and follows the same catch,
cleanup or propagation path as an explicit throw. Inline calls use that path
directly. No shared exception slot needs resetting across calls or reentry.

After IR verification, a worklist propagates escaping throws to callers along
unprotected call edges. Indirect edges pass through logical signatures. If
any such signature can throw, all table entries in the module use the suffix
so that physically shared indirect-call types still match. Reject a possible
escape through the exported entry before emitting Wasm.

## Scope and non-goals

This covers explicit primitive throws in direct synchronous modules. Async
modules, traps, fuel exhaustion and capability failures keep their existing
contracts. The public ABI has no exception result.

## Alternatives considered

- A shared pending-reason global saves result lanes but requires extra care
  around recursion, cleanup and reentry.
- Native Wasm exceptions would require a separate engine compatibility
  decision. Both current engines already execute multi-value returns.

## Consequences

Modules without escaping helper throws keep their previous call layouts.
Affected calls pay for the extra pair and a check. Signature grouping can
overestimate possible targets. Cleanup can suppress a throw at runtime even
when the analysis still requires an outer handler.

## Verification and evidence

The [execution tests](../synchronous-errors.md#executable-evidence) compare
JavaScript with Node Wasm and Wasmtime across direct, recursive and indirect
calls, including reason bits, replacements during cleanup and skipped effects.
The A1 test also checks provider denial. These cases do not establish general
exception conformance.

## Explicit boundary statement

Only a caller inside the guest can consume a private throw result. Exposing
uncaught exceptions and carrying traced reference reasons need further design.

## Related work and follow-up

This extends [synchronous cleanup](0021-synchronous-finally-completions.md)
under [general lowering](0022-general-js-ts-lowering-first.md). More precise
indirect target information could reduce conservative rejection.

## Summary

Private calls can deliver a primitive reason to the caller's existing handler
without changing how a host invokes the module.
