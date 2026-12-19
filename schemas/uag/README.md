# schemas/uag

| Fichier | Rôle |
|---|---|
| `application.v1.schema.json` | Déclaration lisible d'une application (`kind: Application`), le *Source Graph*. |
| `graph.v1.schema.json` | Forme normalisée du graphe (`kind: Graph`) : 22 types de nœuds, 13 types de relations. |
| `examples/` | Exemples valides, vérifiés par la CI. |

Le schéma vérifie la **forme**. Les règles qui demandent de connaître tout le
graphe (unicité des identifiants, références existantes, cycles interdits,
cohérence des contrats) relèvent du Graph Engine (`torkitt-graph-validator`,
Phase 2). Voir [docs/uag](../../docs/reference/uag/README.md).
