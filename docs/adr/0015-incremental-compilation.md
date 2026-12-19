# ADR-015: Compilation incrémentale

## Status

Proposed (19 décembre 2026)

## Context

Les grands projets polyglottes ont des temps de build élevés.

## Decision

Proposition : compilation incrémentale fondée sur le graphe (UAG/TIR-Graph) et un cache adressé par contenu, y compris pour les étapes déléguées.

## Alternatives

- Recompilation complète.
- Déléguer entièrement à chaque toolchain.

## Consequences

+ Boucle de développement rapide.
- Invalidation de cache complexe.

## Security Impact

Le cache doit être protégé contre l'empoisonnement.

## Performance Impact

Gain majeur sur le temps de compilation.

## Migration Strategy

Version initiale en Phase 3.
