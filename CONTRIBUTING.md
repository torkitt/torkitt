# Contribuer à TORKITT

Merci de votre intérêt pour TORKITT. Le projet est en **Phase 0 : Foundation** :
les contributions les plus utiles aujourd'hui portent sur la spécification, les
ADR, les schémas UAG/UAC et l'outillage.

## Avant de commencer

1. Lisez la [Foundation Specification](docs/explanation/foundation/FOUNDATION.md) et les [principes](docs/explanation/foundation/PRINCIPLES.md).
2. Cherchez une issue existante ou ouvrez-en une pour discuter du changement.
3. Un changement qui touche une API publique, le modèle UAG/UAC, la TIR ou les règles d'interopérabilité exige une proposition technique et, si une décision architecturale change, un **ADR** (voir [GOVERNANCE.md](GOVERNANCE.md)).

## Environnement

- Rust : version fixée par `rust-toolchain.toml` (installée automatiquement par `rustup`).
- Commandes à exécuter avant toute pull request :

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo doc --workspace --no-deps
```

## Conventions

- **Crates** : nommées `torkitt-<domaine>[-<sous-domaine>]`, placées dans `crates/<groupe>/`.
- **Dépendances** : déclarées dans `[workspace.dependencies]` puis référencées avec `workspace = true`. Toute nouvelle dépendance externe doit être justifiée dans la pull request.
- **Règles de dépendance entre crates** : voir [docs/architecture/OVERVIEW.md](docs/explanation/architecture/OVERVIEW.md#règles-de-dépendance). `torkitt-core` ne dépend d'aucun moteur.
- **`unsafe`** : interdit par défaut (`unsafe_code = "forbid"` au niveau workspace). Les exceptions, limitées aux crates de compatibilité/FFI, doivent être documentées.
- **API publiques** : documentées (`missing_docs` en avertissement) et versionnées.
- **Commits** : style [Conventional Commits](https://www.conventionalcommits.org/) (`feat:`, `fix:`, `docs:`, `refactor:`, `test:`, `chore:`, `adr:`).
- **Optimisations** : toute optimisation doit préserver la sémantique et être accompagnée d'un benchmark reproductible.

## Processus de pull request

1. Une branche par sujet, à partir de `main`.
2. La CI doit être verte (format, clippy, tests, doc, audit des dépendances).
3. Au moins une revue approuvée par un mainteneur.
4. Mettez à jour `CHANGELOG.md` (section *Unreleased*) et la documentation concernée.

## Documentation

La documentation suit [Diátaxis](https://diataxis.fr/) et le [guide de style](docs/STYLE.md).
Toute nouvelle page est rangée dans un seul type et ajoutée à [docs/README.md](docs/README.md).

## Licence des contributions

Sauf mention contraire explicite, toute contribution soumise est publiée sous la
double licence Apache-2.0 OR MIT, sans conditions supplémentaires.
