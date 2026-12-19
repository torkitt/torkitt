# Changelog

Toutes les évolutions notables de TORKITT sont consignées ici.
Format : [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/) ; versionnement : [SemVer](https://semver.org/lang/fr/).

## [Unreleased]

### Added
- Documentation réorganisée selon Diátaxis (tutoriels, guides pratiques, référence, explications), index `docs/README.md`, guide de style et vérification des liens en CI.
- Schémas JSON UAG (`application`, `graph`) et UAC (`contract`) en brouillon v1, avec exemples et suite de conformité (`conformance/`), validés en CI.
- Dossiers `integrations/` (13 langages), `platforms/`, `templates/`, `examples/` (avec `hello-world`), `tests/`, `tools/`.
- `benchmarks/` : méthodologie ADR-016 et premier benchmark Criterion (`torkitt-bench-core`).
- Phase 0 : Foundation : spécification fondatrice v1.0, ADR-001 à ADR-016, documentation UAG/UAC/compilateur/roadmap.
- Workspace Cargo (edition 2024, resolver 3) avec la première crate `torkitt-core`.
- Fichiers de gouvernance, double licence Apache-2.0 OR MIT, CI GitHub Actions.
