# ADR-012: Compatibility Layer indépendante

## Status

Accepted — 19 décembre 2026

## Context

Les intégrations de langages et plateformes évoluent à un rythme différent du Core.

## Decision

La couche de compatibilité est indépendante : adaptateurs dans `crates/compatibility/` et `integrations/`, aucun moteur ne dépend directement d'un écosystème externe.

## Alternatives

- Intégrations dispersées dans chaque moteur.

## Consequences

+ Adaptateurs remplaçables ; niveaux de support par tiers.
- Une couche supplémentaire.

## Security Impact

Le code FFI est confiné et audité.

## Performance Impact

Le coût des frontières est mesuré par les benchmarks d'interopérabilité.

## Migration Strategy

Tiers A/B/C documentés et vérifiés par la CI.
