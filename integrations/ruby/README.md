# integrations/ruby : Ruby

| Champ | Valeur |
|---|---|
| **Domaines privilégiés** | Écosystème Web |
| **Mécanisme d'intégration** | RPC (HTTP/gRPC) ou extension FFI |
| **Phase cible** | Phase 5+ |
| **Niveau de compatibilité** | Non commencé |

Intégration par services en priorité.

## Contenu attendu

- Le SDK Ruby pour implémenter et consommer des contrats UAC.
- Le générateur de code (types, interfaces, clients) à partir des contrats.
- Les tests d'interopérabilité avec le Core Rust (`tests/compatibility/`).
- Un exemple minimal dans `examples/polyglot-app/`.

## Niveau de compatibilité

Chaque intégration documente ici son niveau (voir
[docs/architecture/COMPATIBILITY.md](../../docs/explanation/architecture/COMPATIBILITY.md)) :
opérations prises en charge, types pris en charge, transports, limites connues.
