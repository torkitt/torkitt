# ADR-008: TIR propriétaire comme IR applicative

## Status

Accepted — 19 décembre 2026

## Context

Les compilateurs existants ne représentent pas nécessairement l'ensemble de l'architecture d'une application polyglotte.

## Decision

Développer une IR applicative propriétaire (TIR-Graph, TIR-Logic, TIR-Execution), sans remplacer les IR et toolchains spécialisés (LLVM IR, CLIF, WASM).

## Alternatives

- Utiliser directement LLVM IR ou MLIR comme IR applicative.

## Consequences

+ TORKITT garde le contrôle de son architecture et peut déléguer la génération du code.
- Une IR de plus à spécifier et maintenir.

## Security Impact

La provenance est conservée dans la TIR pour la traçabilité.

## Performance Impact

Permet des optimisations inter-composants (spécialisation, élimination de code mort à l'échelle de l'application).

## Migration Strategy

Périmètre limité aux besoins applicatifs (mesure contre le risque de complexité).
