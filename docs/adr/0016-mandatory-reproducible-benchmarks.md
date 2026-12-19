# ADR-016: Benchmarks reproductibles obligatoires

## Status

Accepted (19 décembre 2026)

## Context

La promesse de performance doit être vérifiable.

## Decision

Toute affirmation de performance repose sur des benchmarks reproductibles publiant code, scripts, versions, matériel, résultats bruts, P50/P95/P99, conditions et biais connus.

## Alternatives

- Benchmarks internes non publiés.

## Consequences

+ Crédibilité ; détection des régressions.
- Infrastructure de mesure à maintenir.

## Security Impact

Aucun.

## Performance Impact

C'est l'outil de pilotage de la performance.

## Migration Strategy

Benchmarks dès les premières versions ; résultats publiés pour la 1.0.
