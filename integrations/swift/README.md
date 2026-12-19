# integrations/swift : Swift

| Champ | Valeur |
|---|---|
| **Domaines privilégiés** | Plateformes Apple |
| **Mécanisme d'intégration** | C ABI / FFI |
| **Phase cible** | Phase 6 |
| **Niveau de compatibilité** | Non commencé |

Nécessaire pour l'adaptateur iOS.

## Contenu attendu

- Le SDK Swift pour implémenter et consommer des contrats UAC.
- Le générateur de code (types, interfaces, clients) à partir des contrats.
- Les tests d'interopérabilité avec le Core Rust (`tests/compatibility/`).
- Un exemple minimal dans `examples/polyglot-app/`.

## Niveau de compatibilité

Chaque intégration documente ici son niveau (voir
[docs/architecture/COMPATIBILITY.md](../../docs/explanation/architecture/COMPATIBILITY.md)) :
opérations prises en charge, types pris en charge, transports, limites connues.
