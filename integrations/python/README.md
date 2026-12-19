# integrations/python : Python

| Champ | Valeur |
|---|---|
| **Domaines privilégiés** | IA, ML, Data Science, Automation |
| **Mécanisme d'intégration** | Bindings natifs (PyO3) ou processus séparé via RPC |
| **Phase cible** | MVP (Phase 5, premier adaptateur) |
| **Niveau de compatibilité** | Non commencé |

Premier langage non Rust du MVP : appel d'une implémentation Python depuis un service Rust.

## Contenu attendu

- Le SDK Python pour implémenter et consommer des contrats UAC.
- Le générateur de code (types, interfaces, clients) à partir des contrats.
- Les tests d'interopérabilité avec le Core Rust (`tests/compatibility/`).
- Un exemple minimal dans `examples/polyglot-app/`.

## Niveau de compatibilité

Chaque intégration documente ici son niveau (voir
[docs/architecture/COMPATIBILITY.md](../../docs/explanation/architecture/COMPATIBILITY.md)) :
opérations prises en charge, types pris en charge, transports, limites connues.
