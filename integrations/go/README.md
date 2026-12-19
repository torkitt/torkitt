# integrations/go : Go

| Champ | Valeur |
|---|---|
| **Domaines privilégiés** | Cloud, infrastructure, systèmes distribués |
| **Mécanisme d'intégration** | RPC (gRPC) ou cgo via C ABI |
| **Phase cible** | Phase 5+ |
| **Niveau de compatibilité** | Non commencé |

RPC privilégié pour éviter le coût de cgo.

## Contenu attendu

- Le SDK Go pour implémenter et consommer des contrats UAC.
- Le générateur de code (types, interfaces, clients) à partir des contrats.
- Les tests d'interopérabilité avec le Core Rust (`tests/compatibility/`).
- Un exemple minimal dans `examples/polyglot-app/`.

## Niveau de compatibilité

Chaque intégration documente ici son niveau (voir
[docs/architecture/COMPATIBILITY.md](../../docs/explanation/architecture/COMPATIBILITY.md)) :
opérations prises en charge, types pris en charge, transports, limites connues.
