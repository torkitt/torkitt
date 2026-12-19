# Documentation TORKITT

La documentation suit le cadre [Diátaxis](https://diataxis.fr/), utilisé par de
nombreux projets open source. Chaque page appartient à **un seul** des quatre
types, selon le besoin du lecteur.

| | **Apprendre** | **Agir** |
|---|---|---|
| **Pratique** | [Tutoriels](tutorials/README.md) : apprendre en faisant, pas à pas | [Guides pratiques](how-to/README.md) : réaliser une tâche précise |
| **Théorie** | [Explications](explanation/README.md) : comprendre le pourquoi | [Référence](reference/README.md) : décrire précisément ce qui existe |

## Par où commencer

- Vous découvrez TORKITT : [Premiers pas](tutorials/getting-started.md).
- Vous voulez contribuer : [CONTRIBUTING.md](../CONTRIBUTING.md), puis [Ajouter une crate](how-to/add-a-crate.md).
- Vous cherchez la vision et l'architecture : [Spécification fondatrice](explanation/foundation/FOUNDATION.md).
- Vous écrivez un fichier `torkitt.yaml` ou un contrat : [Référence UAG](reference/uag/README.md) et [Référence UAC](reference/uac/README.md).

## Plan complet

### Tutoriels

- [Premiers pas : construire TORKITT et valider sa première application](tutorials/getting-started.md)

### Guides pratiques

- [Ajouter une crate au workspace](how-to/add-a-crate.md)
- [Proposer un ADR](how-to/write-an-adr.md)
- [Ajouter l'intégration d'un langage](how-to/add-a-language-integration.md)
- [Valider des fichiers UAG et UAC](how-to/validate-schemas.md)
- [Lancer et publier un benchmark](how-to/run-benchmarks.md)

### Référence

- [UAG : Universal Application Graph](reference/uag/README.md)
- [UAC : Universal Application Contract](reference/uac/README.md)
- [CLI `torkitt`](reference/cli.md)
- [Schémas JSON](../schemas/README.md)
- [Glossaire](reference/GLOSSARY.md)

### Explications

- [Spécification fondatrice](explanation/foundation/FOUNDATION.md) · [Vision](explanation/foundation/VISION.md) · [Principes](explanation/foundation/PRINCIPLES.md)
- [Architecture](explanation/architecture/OVERVIEW.md) · [Core et monorepo](explanation/architecture/CORE.md) · [Moteurs](explanation/architecture/ENGINES.md) · [Runtime](explanation/architecture/RUNTIME.md) · [Compatibilité](explanation/architecture/COMPATIBILITY.md) · [Sécurité](explanation/architecture/SECURITY.md)
- [Compilateur hybride et TIR](explanation/compiler/README.md)

### Décisions et planification

- [Architecture Decision Records](adr/README.md)
- [Roadmap](roadmap/ROADMAP.md)

## Contribuer à la documentation

Respectez le [guide de style](STYLE.md). Une page nouvelle doit être rangée dans
un seul type Diátaxis et ajoutée à ce plan.
