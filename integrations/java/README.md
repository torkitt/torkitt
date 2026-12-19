# integrations/java : Java

| Champ | Valeur |
|---|---|
| **Domaines privilégiés** | Enterprise, Backend, écosystème JVM |
| **Mécanisme d'intégration** | JNI ou RPC (gRPC) |
| **Phase cible** | Phase 5 |
| **Niveau de compatibilité** | Non commencé |

Toolchain Java délégué (ADR-009) pour la compilation.

## Contenu attendu

- Le SDK Java pour implémenter et consommer des contrats UAC.
- Le générateur de code (types, interfaces, clients) à partir des contrats.
- Les tests d'interopérabilité avec le Core Rust (`tests/compatibility/`).
- Un exemple minimal dans `examples/polyglot-app/`.

## Niveau de compatibilité

Chaque intégration documente ici son niveau (voir
[docs/architecture/COMPATIBILITY.md](../../docs/explanation/architecture/COMPATIBILITY.md)) :
opérations prises en charge, types pris en charge, transports, limites connues.
