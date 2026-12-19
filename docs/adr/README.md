# Architecture Decision Records

Les ADR conservent les raisons des décisions architecturales. Une décision **Accepted** ne doit pas être modifiée sans analyse de ses conséquences : elle est remplacée par un nouvel ADR (statut *Superseded*).

## Registre

| ADR | Décision | Statut |
|---|---|---|
| [ADR-001](0001-polyglot-architecture.md) | Architecture polyglotte | Accepted |
| [ADR-002](0002-multi-ui.md) | Interface multi-backend | Accepted |
| [ADR-003](0003-hybrid-compiler.md) | Compilateur hybride | Accepted |
| [ADR-004](0004-torkitt-identity.md) | Identité TORKITT | Accepted |
| [ADR-005](0005-rust-core.md) | Rust comme langage du Core | Accepted |
| [ADR-006](0006-uag-central-model.md) | UAG comme modèle architectural central | Accepted |
| [ADR-007](0007-uac-universal-contracts.md) | UAC comme modèle de contrats universels | Accepted |
| [ADR-008](0008-proprietary-tir.md) | TIR propriétaire comme IR applicative | Accepted |
| [ADR-009](0009-reuse-external-toolchains.md) | Réutilisation des toolchains externes | Accepted |
| [ADR-010](0010-modular-engines.md) | Architecture modulaire par moteurs | Accepted |
| [ADR-011](0011-modular-monolith-default.md) | Modular Monolith comme runtime par défaut | Accepted |
| [ADR-012](0012-independent-compatibility-layer.md) | Compatibility Layer indépendante | Accepted |
| [ADR-013](0013-isolated-versioned-plugins.md) | Plugins isolés et versionnés | Proposed |
| [ADR-014](0014-evolvable-contract-formats.md) | Formats de contrats évolutifs | Proposed |
| [ADR-015](0015-incremental-compilation.md) | Compilation incrémentale | Proposed |
| [ADR-016](0016-mandatory-reproducible-benchmarks.md) | Benchmarks reproductibles obligatoires | Accepted |

## Proposer un ADR

1. Copier [TEMPLATE.md](TEMPLATE.md) sous `NNNN-titre-court.md` (numéro suivant).
2. Statut initial : *Proposed*.
3. Ouvrir une pull request ; la décision passe à *Accepted* ou *Rejected* après revue (voir [GOVERNANCE.md](../../GOVERNANCE.md)).
