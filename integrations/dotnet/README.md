# integrations/dotnet : C# / .NET

| Champ | Valeur |
|---|---|
| **Domaines privilégiés** | Desktop, Enterprise, .NET |
| **Mécanisme d'intégration** | P/Invoke (C ABI) ou RPC |
| **Phase cible** | Phase 5+ |
| **Niveau de compatibilité** | Non commencé |

Toolchain Roslyn / .NET SDK délégué.

## Contenu attendu

- Le SDK C# / .NET pour implémenter et consommer des contrats UAC.
- Le générateur de code (types, interfaces, clients) à partir des contrats.
- Les tests d'interopérabilité avec le Core Rust (`tests/compatibility/`).
- Un exemple minimal dans `examples/polyglot-app/`.

## Niveau de compatibilité

Chaque intégration documente ici son niveau (voir
[docs/architecture/COMPATIBILITY.md](../../docs/explanation/architecture/COMPATIBILITY.md)) :
opérations prises en charge, types pris en charge, transports, limites connues.
