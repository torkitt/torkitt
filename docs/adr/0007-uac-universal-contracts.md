# ADR-007: UAC comme modèle de contrats universels

## Status

Accepted (19 décembre 2026)

## Context

Une même interface doit pouvoir être implémentée en Rust, Java, Python ou C#, localement ou à distance.

## Decision

Le Universal Application Contract décrit identité, version, opérations, types, erreurs, authentification, autorisation, transports, contraintes de performance et règles d'évolution, avec une représentation canonique interne et des exports (Protobuf, JSON Schema, OpenAPI, AsyncAPI, WASM Component Model).

## Alternatives

- Adopter un seul standard existant (OpenAPI ou Protobuf) comme modèle interne.

## Consequences

+ Implémentations interchangeables ; évolution contrôlée.
- Correspondance à maintenir avec les standards externes.

## Security Impact

Les exigences d'authentification et de permissions font partie du contrat.

## Performance Impact

Le transport `native` permet des appels sans sérialisation dans le monolithe modulaire.

## Migration Strategy

Phase 2 : schéma, validation, registre. Voir docs/reference/uac.
