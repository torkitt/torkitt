# integrations/javascript : JavaScript

| Champ | Valeur |
|---|---|
| **Domaines privilégiés** | Web, intégrations runtime (Node.js, navigateur) |
| **Mécanisme d'intégration** | WebAssembly + bindings JS, N-API pour Node.js |
| **Phase cible** | Phase 5 |
| **Niveau de compatibilité** | Non commencé |

Contrats UAC exportés en modules ES.

## Contenu attendu

- Le SDK JavaScript pour implémenter et consommer des contrats UAC.
- Le générateur de code (types, interfaces, clients) à partir des contrats.
- Les tests d'interopérabilité avec le Core Rust (`tests/compatibility/`).
- Un exemple minimal dans `examples/polyglot-app/`.

## Niveau de compatibilité

Chaque intégration documente ici son niveau (voir
[docs/architecture/COMPATIBILITY.md](../../docs/explanation/architecture/COMPATIBILITY.md)) :
opérations prises en charge, types pris en charge, transports, limites connues.
