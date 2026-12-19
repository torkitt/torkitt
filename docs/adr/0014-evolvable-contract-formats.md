# ADR-014: Formats de contrats évolutifs

## Status

Proposed (19 décembre 2026)

## Context

Les contrats doivent évoluer sans casser les consommateurs.

## Decision

Proposition : règles de compatibilité formelles (voir docs/reference/uac), vérification automatique des changements incompatibles et migrations explicites.

## Alternatives

- Versionnement manuel non vérifié.

## Consequences

+ Évolution sûre.
- Outillage de comparaison de schémas à construire.

## Security Impact

Évite les changements silencieux de sémantique de sécurité.

## Performance Impact

Aucun à l'exécution.

## Migration Strategy

À décider en Phase 2.
