# integrations/typescript : TypeScript

| Champ | Valeur |
|---|---|
| **Domaines privilégiés** | Applications Web, APIs, outillage |
| **Mécanisme d'intégration** | Comme JavaScript, avec types générés depuis les contrats |
| **Phase cible** | Phase 5 |
| **Niveau de compatibilité** | Non commencé |

Génération de déclarations .d.ts à partir des contrats UAC.

## Contenu attendu

- Le SDK TypeScript pour implémenter et consommer des contrats UAC.
- Le générateur de code (types, interfaces, clients) à partir des contrats.
- Les tests d'interopérabilité avec le Core Rust (`tests/compatibility/`).
- Un exemple minimal dans `examples/polyglot-app/`.

## Niveau de compatibilité

Chaque intégration documente ici son niveau (voir
[docs/architecture/COMPATIBILITY.md](../../docs/explanation/architecture/COMPATIBILITY.md)) :
opérations prises en charge, types pris en charge, transports, limites connues.
