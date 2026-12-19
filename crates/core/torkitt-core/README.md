# torkitt-core

Core Engine (E01) de TORKITT : fondations et primitives partagées par tous les moteurs.

Règle d'architecture n°1 : cette crate **ne dépend d'aucun moteur spécialisé**.

Contenu actuel (Phase 0) :

- `Identifier` : identifiant validé utilisé par les nœuds UAG et les contrats UAC.
- `SchemaVersion` : version sémantique des schémas (`apiVersion`, versions de contrats).
- `API_VERSION` : version courante des formats déclaratifs (`torkitt.dev/v1`).
