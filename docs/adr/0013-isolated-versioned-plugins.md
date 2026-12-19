# ADR-013: Plugins isolés et versionnés

## Status

Proposed — 19 décembre 2026

## Context

Les plugins tiers sont un vecteur majeur de vulnérabilités.

## Decision

Proposition : exécuter les plugins dans un bac à sable (WASM Component Model par défaut) avec permissions minimales déclarées et versionnement du contrat de plugin.

## Alternatives

- Plugins natifs chargés dynamiquement sans isolation.

## Consequences

+ Sécurité ; portabilité.
- Coût d'appel ; certaines capacités natives indisponibles.

## Security Impact

Permissions minimales, isolation mémoire.

## Performance Impact

À mesurer.

## Migration Strategy

À décider avant la Phase 7.
