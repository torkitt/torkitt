# Valider des fichiers UAG et UAC

## Valider tous les fichiers connus

```console
$ python3 -m pip install jsonschema pyyaml
$ python3 tools/scripts/validate_schemas.py
```

Le script valide :

- les exemples `schemas/*/examples/*.yaml` ;
- les déclarations `examples/*/torkitt.yaml` ;
- les cas `conformance/*/valid/*.yaml`, qui doivent être acceptés ;
- les cas `conformance/*/invalid/*.yaml`, qui doivent être rejetés.

## Ajouter un cas de conformité

1. Écrivez le fichier dans `conformance/uag/` ou `conformance/uac/`, sous `valid/` ou `invalid/`.
2. Pour un cas invalide, commencez par un commentaire `# reason:` qui nomme la règle violée.
3. Faites en sorte qu'un cas invalide ne viole **qu'une seule** règle.
4. Relancez le script : le cas apparaît avec `[+]`.

## Modifier un schéma

Un changement compatible (champ facultatif ajouté) reste en `torkitt.dev/v1`.
Un changement incompatible exige une nouvelle `apiVersion` et un ADR (voir
[Proposer un ADR](write-an-adr.md)).
