<div align="center">

# TORKITT

**Technology Orchestration, Runtime, Knowledge, Integration & Transformation**

*Universal Application Framework — Build Beyond Limits.*

[![CI](https://github.com/torkitt/torkitt/actions/workflows/ci.yml/badge.svg)](https://github.com/torkitt/torkitt/actions/workflows/ci.yml)
![Statut](https://img.shields.io/badge/statut-Phase%200%20%E2%80%94%20Foundation-orange)
![Licence](https://img.shields.io/badge/licence-Apache--2.0%20OR%20MIT-blue)

</div>

TORKITT est une plateforme universelle de développement logiciel, modulaire et
polyglotte, dont le noyau est écrit en Rust. Elle orchestre les technologies,
les environnements d'exécution, les connaissances architecturales et les
intégrations pour **décrire, compiler, exécuter, connecter et déployer** tous
types d'applications à partir d'un modèle architectural commun.

> TORKITT doit unifier la manière de concevoir les applications sans imposer
> une seule manière de les implémenter.

## Signification

| Lettre | Mot | Rôle |
|---|---|---|
| **T** | Technology | Unification des technologies et des écosystèmes. |
| **O** | Orchestration | Coordination intelligente des composants et des architectures. |
| **R** | Runtime | Exécution adaptable et multiplateforme. |
| **K** | Knowledge | Intelligence architecturale, analyse et connaissance des systèmes. |
| **I** | Integration | Interopérabilité des langages, outils et services. |
| **T** | Transformation | Compilation, optimisation et adaptation. |

## Piliers

| Modèle | Choix |
|---|---|
| Langage du noyau | Rust |
| Modèle de langages | Polyglotte (C ABI, WASM Component Model, JNI, Python, JS, RPC…) |
| Modèle d'interface | Multi-backend (Web, Desktop, Mobile, Native, Graphics) |
| Modèle de compilation | Hybride : IR propriétaire (TIR) + toolchains éprouvés (LLVM, Cranelift, WASI…) |

Les trois innovations fondamentales :

- **UAG — Universal Application Graph** : la structure de l'application, indépendante du langage. Voir [`docs/uag`](docs/uag/README.md).
- **UAC — Universal Application Contract** : les interfaces et engagements entre composants. Voir [`docs/uac`](docs/uac/README.md).
- **TIR — TORKITT Intermediate Representation** : l'IR applicative du compilateur hybride. Voir [`docs/compiler`](docs/compiler/README.md).

## Statut

⚠️ **Phase 0 — Foundation.** Ce dépôt contient la spécification fondatrice, les
ADR, les conventions et un workspace Cargo minimal compilable. Aucune
fonctionnalité n'est encore utilisable en production, et aucun niveau de
compatibilité n'est encore certifié. Voir la [roadmap](docs/roadmap/ROADMAP.md).

## Documentation

| Section | Contenu |
|---|---|
| [Foundation](docs/foundation/FOUNDATION.md) | Spécification fondatrice v1.0 |
| [Vision](docs/foundation/VISION.md) · [Principes](docs/foundation/PRINCIPLES.md) · [Glossaire](docs/foundation/GLOSSARY.md) | Positionnement et vocabulaire |
| [Architecture](docs/architecture/OVERVIEW.md) | Couches, moteurs, règles de dépendance |
| [ADR](docs/adr/README.md) | Registre des décisions d'architecture |
| [UAG](docs/uag/README.md) · [UAC](docs/uac/README.md) | Modèle architectural et contrats |
| [Compilateur](docs/compiler/README.md) | Pipeline hybride et TIR |
| [Roadmap](docs/roadmap/ROADMAP.md) | Phases 0 à 8 et périmètre du MVP |

## Démarrer (contributeurs)

```bash
git clone https://github.com/torkitt/torkitt.git
cd torkitt
cargo build --workspace
cargo test --workspace
```

La version de Rust est fixée par [`rust-toolchain.toml`](rust-toolchain.toml).
Avant de contribuer, lisez [CONTRIBUTING.md](CONTRIBUTING.md) et
[GOVERNANCE.md](GOVERNANCE.md).

## Licence

Double licence, au choix : [Apache-2.0](LICENSE-APACHE) ou [MIT](LICENSE-MIT).
