# ADR-005: Rust comme langage du Core

## Status

Accepted — 19 décembre 2026

## Context

Le framework doit fournir un noyau performant, sûr et portable.

## Decision

Rust est le langage du Core, du Graph Engine, du Compiler Engine et des principaux runtimes.

## Alternatives

- C++ : performance comparable mais sécurité mémoire non garantie.
- Go / langages à GC : pauses et empreinte incompatibles avec l'embarqué.

## Consequences

+ Sécurité mémoire, performance, portabilité, écosystème (Tokio, Cranelift, Wasmtime, wgpu).
- Courbe d'apprentissage ; temps de compilation.

## Security Impact

Sécurité mémoire par défaut ; `unsafe` interdit hors crates FFI.

## Performance Impact

Absence de GC ; abstractions à coût nul.

## Migration Strategy

Les autres langages restent utilisables via les adaptateurs et les contrats.
