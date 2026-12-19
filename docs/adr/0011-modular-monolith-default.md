# ADR-011: Modular Monolith comme runtime par défaut

## Status

Accepted (19 décembre 2026)

## Context

Imposer les microservices à chaque application augmente les coûts opérationnels.

## Decision

Le runtime démarre en monolithe modulaire et permet une séparation progressive vers multi-process puis distribué.

## Alternatives

- Microservices par défaut.

## Consequences

+ Les projets simples restent légers et les grands systèmes peuvent évoluer.
- Les frontières de modules doivent être respectées pour permettre la séparation.

## Security Impact

Isolation moindre qu'en multi-process ; le passage en multi-process reste possible pour les composants sensibles.

## Performance Impact

Appels natifs sans sérialisation ni réseau.

## Migration Strategy

La séparation d'un module ne doit pas exiger de réécriture architecturale.
