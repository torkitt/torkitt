# integrations/cpp : C++

| Champ | Valeur |
|---|---|
| **Domaines privilégiés** | Graphics, Gaming, bibliothèques haute performance |
| **Mécanisme d'intégration** | C ABI / FFI (via une couche C) |
| **Phase cible** | Phase 5 |
| **Niveau de compatibilité** | Non commencé |

Les types C++ sont exposés à travers une façade C générée.

## Contenu attendu

- Le SDK C++ pour implémenter et consommer des contrats UAC.
- Le générateur de code (types, interfaces, clients) à partir des contrats.
- Les tests d'interopérabilité avec le Core Rust (`tests/compatibility/`).
- Un exemple minimal dans `examples/polyglot-app/`.

## Niveau de compatibilité

Chaque intégration documente ici son niveau (voir
[docs/architecture/COMPATIBILITY.md](../../docs/explanation/architecture/COMPATIBILITY.md)) :
opérations prises en charge, types pris en charge, transports, limites connues.
