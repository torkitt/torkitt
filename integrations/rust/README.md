# integrations/rust : Rust

| Champ | Valeur |
|---|---|
| **Domaines privilégiés** | Core, Runtime, Compiler, Networking, Systems |
| **Mécanisme d'intégration** | Natif (crates du workspace) |
| **Phase cible** | MVP (Phase 1) |
| **Niveau de compatibilité** | Non commencé |

Intégration directe : un module Rust implémente un contrat UAC par un trait généré.

## Contenu attendu

- Le SDK Rust pour implémenter et consommer des contrats UAC.
- Le générateur de code (types, interfaces, clients) à partir des contrats.
- Les tests d'interopérabilité avec le Core Rust (`tests/compatibility/`).
- Un exemple minimal dans `examples/polyglot-app/`.

## Niveau de compatibilité

Chaque intégration documente ici son niveau (voir
[docs/architecture/COMPATIBILITY.md](../../docs/explanation/architecture/COMPATIBILITY.md)) :
opérations prises en charge, types pris en charge, transports, limites connues.
