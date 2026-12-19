# ADR-006: UAG comme modèle architectural central

## Status

Accepted (19 décembre 2026)

## Context

Les frameworks décrivent UI, services, entités, APIs, autorisations, événements et workflows avec des modèles séparés.

## Decision

Le Universal Application Graph est la représentation structurelle centrale de chaque application, indépendante du langage d'implémentation. Trois niveaux : Source Graph, Semantic Graph, Execution Graph.

## Alternatives

- Configuration ad hoc par moteur.
- Modèle centré sur le code source d'un seul langage.

## Consequences

+ Analyse statique globale, détection de problèmes architecturaux.
- Le schéma doit être soigneusement versionné.

## Security Impact

Les politiques et permissions sont des nœuds de premier ordre, vérifiables statiquement.

## Performance Impact

La construction du graphe doit rester incrémentale pour les grands projets.

## Migration Strategy

Schéma `torkitt.dev/v1` en Phase 2. Voir docs/reference/uag.
