# Ajouter l'intégration d'un langage

Ce guide prépare le support d'un langage qui n'est pas encore dans
[`integrations/`](../../integrations/README.md).

## Étapes

1. Choisissez le mécanisme d'intégration (ADR-001, ADR-009) :
   C ABI / FFI, WASM Component Model, bindings natifs, runtime dédié ou RPC.
2. Créez `integrations/<langage>/README.md` sur le modèle d'un dossier existant : domaines, mécanisme, phase cible, niveau de compatibilité.
3. Ajoutez la valeur du langage à l'énumération `language` de [`schemas/uag/application.v1.schema.json`](../../schemas/uag/application.v1.schema.json).
4. Ajoutez la ligne du langage au tableau de [`integrations/README.md`](../../integrations/README.md).
5. Si l'intégration demande du code Rust (FFI, bindings), créez la crate `crates/compatibility/torkitt-<langage>` (voir [Ajouter une crate](add-a-crate.md)).
6. Ajoutez au moins un test d'interopérabilité dans `tests/compatibility/`.

## Vérifier

```console
$ python3 tools/scripts/validate_schemas.py
$ cargo test --workspace
```
