# integrations/kotlin : Kotlin

| Champ | Valeur |
|---|---|
| **Domaines privilégiés** | Android, JVM, Multiplatform |
| **Mécanisme d'intégration** | JNI (JVM) ou bindings natifs Kotlin/Native |
| **Phase cible** | Phase 5 / 6 |
| **Niveau de compatibilité** | Non commencé |

Partage le socle JVM de l'intégration Java.

## Contenu attendu

- Le SDK Kotlin pour implémenter et consommer des contrats UAC.
- Le générateur de code (types, interfaces, clients) à partir des contrats.
- Les tests d'interopérabilité avec le Core Rust (`tests/compatibility/`).
- Un exemple minimal dans `examples/polyglot-app/`.

## Niveau de compatibilité

Chaque intégration documente ici son niveau (voir
[docs/architecture/COMPATIBILITY.md](../../docs/explanation/architecture/COMPATIBILITY.md)) :
opérations prises en charge, types pris en charge, transports, limites connues.
