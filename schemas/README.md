# schemas/

Schémas formels des formats déclaratifs TORKITT, au format
[JSON Schema 2020-12](https://json-schema.org/draft/2020-12/schema). Ils
valident aussi bien les fichiers YAML que JSON.

| Dossier | Contenu | Statut |
|---|---|---|
| [`uag/`](uag/) | Universal Application Graph : déclaration d'application et graphe de nœuds | Brouillon v1 |
| [`uac/`](uac/) | Universal Application Contract : contrats de services | Brouillon v1 |
| [`configuration/`](configuration/) | Configuration du projet et des moteurs | Prévu (Phase 1) |
| [`manifests/`](manifests/) | Manifestes de plugins et d'intégrations | Prévu (Phase 5) |

## Règles

- Chaque schéma porte son `apiVersion` (`torkitt.dev/v1`) et son `kind`.
- Les identifiants suivent la règle de `torkitt_core::Identifier` : kebab-case, `^[a-z][a-z0-9]*(-[a-z0-9]+)*$`, 128 caractères au plus.
- Les versions suivent `torkitt_core::SchemaVersion` : `MAJOR.MINOR.PATCH`.
- Un changement incompatible d'un schéma exige une nouvelle `apiVersion` (`torkitt.dev/v2`) et un ADR.

## Valider

```console
$ pip install jsonschema pyyaml
$ python3 tools/scripts/validate_schemas.py
```

Le script valide chaque exemple de `schemas/*/examples/` et chaque cas de
`conformance/` (les cas `invalid/` doivent être rejetés). La CI l'exécute à
chaque push.
