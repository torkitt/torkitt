# ADR-009: Réutilisation des toolchains externes

## Status

Accepted — 19 décembre 2026

## Context

Recréer les compilateurs de chaque langage est irréaliste.

## Decision

TORKITT distingue cinq modes : compilation directe, compilation déléguée à un toolchain externe, intégration par FFI, exécution par runtime dédié, communication à distance via RPC.

## Alternatives

- Tout compiler directement depuis la TIR.

## Consequences

+ Couverture large rapidement.
- Versions des toolchains à certifier et à suivre.

## Security Impact

Les toolchains externes font partie de la chaîne d'approvisionnement : versions épinglées et vérifiées.

## Performance Impact

Le cache de build doit couvrir les étapes déléguées.

## Migration Strategy

Toolchains certifiés en Phase 8.
