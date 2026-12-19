# schemas/uac

| Fichier | Rôle |
|---|---|
| `contract.v1.schema.json` | Contrat de service (`kind: Contract`) : opérations, types, erreurs, sécurité, transports, performance. |
| `examples/` | Exemples valides, vérifiés par la CI. |

Types primitifs reconnus : `bool`, `i32`, `i64`, `u32`, `u64`, `f32`, `f64`,
`string`, `bytes`, `UUID`, `Timestamp`, `Duration`. Suffixes : `[]` pour une
liste, `?` pour un champ facultatif. Les types nommés (PascalCase) sont définis
dans `spec.types`.

Les exports vers Protobuf, OpenAPI, AsyncAPI et WIT seront générés à partir de
cette représentation (Phase 2). Voir [docs/uac](../../docs/reference/uac/README.md).
