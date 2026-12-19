# Ajouter une crate au workspace

Ce guide crée une crate `torkitt-<nom>` qui respecte les conventions et les
règles de dépendance de TORKITT.

## Prérequis

- Savoir à quel groupe appartient la crate : `core`, `graph`, `contracts`, `compiler`, `runtime`, `engines`, `compatibility`, `build`, `deployment`, `platform` ou `tooling`.
- Avoir lu les [règles de dépendance](../explanation/architecture/OVERVIEW.md#règles-de-dépendance).

## Étapes

1. Créez la crate dans son groupe :

   ```console
   $ cargo new --lib crates/graph/torkitt-graph
   ```

2. Remplacez son `Cargo.toml` par les métadonnées héritées du workspace :

   ```toml
   [package]
   name = "torkitt-graph"
   description = "TORKITT Graph Engine (E02)."
   version.workspace = true
   edition.workspace = true
   rust-version.workspace = true
   license.workspace = true
   repository.workspace = true
   homepage.workspace = true
   authors.workspace = true

   [dependencies]
   torkitt-core.workspace = true

   [lints]
   workspace = true
   ```

3. Ajoutez le groupe aux membres du `Cargo.toml` racine s'il n'y figure pas (`"crates/graph/*"`), et la crate à `[workspace.dependencies]` si d'autres crates en dépendent.
4. Déclarez toute dépendance externe dans `[workspace.dependencies]`, puis référencez-la avec `workspace = true`.
5. Documentez chaque élément public (`missing_docs` est actif) et ajoutez un `README.md` à la crate.

## Vérifier

```console
$ cargo fmt --all -- --check
$ cargo clippy --workspace --all-targets -- -D warnings
$ cargo test --workspace
$ cargo deny check
```
