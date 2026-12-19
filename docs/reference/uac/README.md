# Universal Application Contract (UAC)

> Innovation centrale de TORKITT (ADR-007). Statut : **brouillon de spécification**, schéma non stabilisé.

L'UAG décrit la structure. L'UAC décrit **les engagements et les interfaces** :
comment les composants d'une application communiquent.

## Objectifs

Un contrat est indépendant du langage, du système d'exploitation, de
l'implémentation, du framework d'origine et du mode d'exécution. Une même
interface doit pouvoir être implémentée en Rust, Java, Python ou C#.

## Structure d'un contrat

1. Identité et version.
2. Opérations disponibles.
3. Types d'entrée.
4. Types de sortie.
5. Erreurs possibles.
6. Authentification.
7. Autorisation.
8. Protocoles supportés.
9. Contraintes de performance facultatives.
10. Compatibilité et règles d'évolution.

## Exemple

Voir [`schemas/uac/examples/user-contract.yaml`](../../../schemas/uac/examples/user-contract.yaml).

## Implémentations multilangages

```
UAC: UserService
       ├── Rust implementation
       ├── Java implementation
       ├── Python implementation
       ├── C# implementation
       └── Remote implementation
```

Le développeur sélectionne l'implémentation selon ses besoins ; le transport
`native` permet un appel direct dans le monolithe modulaire.

## Compatibilité des versions

| Modification | Compatibilité |
|---|---|
| Ajouter une opération facultative | Généralement compatible |
| Ajouter un champ facultatif | Généralement compatible |
| Supprimer un champ | Potentiellement incompatible |
| Changer un type | Généralement incompatible |
| Changer la sémantique d'une opération | Incompatible sans migration |

Une évolution incompatible entraîne une nouvelle version majeure du contrat ou
une stratégie de migration explicite. La règle de compatibilité de base est
implémentée par `torkitt_core::SchemaVersion::is_compatible_with`.

## Formats d'échange

Représentation canonique interne, puis exports vers :

- Protobuf ;
- JSON Schema ;
- OpenAPI ;
- AsyncAPI ;
- WebAssembly Component Model (WIT) ;
- IDL propriétaire TORKITT.

Le format propriétaire doit apporter une valeur réelle : on ne recrée pas sans
nécessité les standards éprouvés.

## Travaux de la Phase 2

- Schéma formel dans `schemas/uac/`.
- Crates `torkitt-contract`, `torkitt-contract-schema`, `torkitt-contract-validator`, `torkitt-contract-registry`.
- Détection automatique des changements incompatibles (ADR-014, proposé).
