# ADR-003: Compilateur hybride

## Status

Accepted (19 décembre 2026)

## Context

Un compilateur universel écrit de zéro est un risque considérable. Un simple wrapper autour de rustc n'apporterait aucune compréhension de l'architecture applicative.

## Decision

TORKITT possède son propre modèle intermédiaire (TIR), son analyse sémantique et ses optimisations applicatives, mais réutilise des compilateurs et backends éprouvés (LLVM/rustc, Cranelift, Wasmtime/WASI, toolchains Java, .NET, Python, JS, GCC).

## Alternatives

- Compilateur complet propriétaire.
- Orchestrateur de build sans analyse sémantique.

## Consequences

+ Contrôle de l'architecture et des optimisations transverses ; réutilisation de décennies de travail sur les backends.
- Dépendance aux toolchains externes ; adaptateurs à maintenir.

## Security Impact

Analyse statique des contrats et permissions à la compilation (sans remplacer les contrôles runtime).

## Performance Impact

Les optimisations ne sont activées que lorsqu'elles sont correctes pour le langage, le runtime et la cible.

## Migration Strategy

Phase 3 : AST initial, sémantique, TIR, backend natif. Voir docs/explanation/compiler.
