# ADR-010: Architecture modulaire par moteurs

## Status

Accepted — 19 décembre 2026

## Context

Un framework universel monolithique deviendrait impossible à maintenir et alourdirait chaque application.

## Decision

TORKITT est découpé en 18 moteurs (E01–E18) communiquant par contrats, compilables et testables indépendamment, avec des dépendances explicites.

## Alternatives

- Un seul crate monolithique.

## Consequences

+ Runtime minimal léger ; évolution indépendante.
- Coordination des versions entre crates.

## Security Impact

Surface d'attaque limitée aux moteurs activés.

## Performance Impact

Les moteurs optionnels sont activés par features.

## Migration Strategy

Règles de dépendance vérifiées par tests d'architecture.
