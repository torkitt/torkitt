# TORKITT : Foundation Specification v1.0

| | |
|---|---|
| **Nom** | TORKITT : Technology Orchestration, Runtime, Knowledge, Integration & Transformation |
| **Sous-titre** | Universal Application Framework : *Build Beyond Limits.* |
| **Classification** | Plateforme universelle de développement et d'exécution logicielle |
| **Statut** | Foundation architecture : initial engineering baseline |
| **Date** | 19 décembre 2026 |
| **Core language** | Rust |
| **Language model** | Polyglot |
| **Interface model** | Multi-backend |
| **Compiler model** | Hybrid |

Document de référence pour l'architecture, les décisions techniques, le
développement et la gouvernance du projet.

> Cette spécification est fondatrice : elle n'est ni une implémentation ni une
> certification de compatibilité. Les schémas définitifs, les interfaces Rust et
> les ADR détaillés devront être transformés en spécifications testables avant
> d'être considérés comme stables.

## Table des matières

1. [Vision et positionnement](VISION.md)
2. [Décisions architecturales fondamentales](../../adr/README.md)
3. [Architecture globale](../architecture/OVERVIEW.md) · [Moteurs](../architecture/ENGINES.md)
4. [Universal Application Graph (UAG)](../../reference/uag/README.md)
5. [Universal Application Contract (UAC)](../../reference/uac/README.md)
6. [Compilateur hybride et TIR](../compiler/README.md)
7. [Runtime et ARE](../architecture/RUNTIME.md)
8. [Universal Compatibility Layer](../architecture/COMPATIBILITY.md)
9. [Sécurité et permissions](../architecture/SECURITY.md)
10. [Registre des ADR](../../adr/README.md)
11. [Monorepo et règles Cargo](../architecture/CORE.md)
12. [CLI officielle](#12-cli-officielle)
13. [Plan de développement et MVP](../../roadmap/ROADMAP.md)
14. [Qualité, benchmarks et gouvernance](#15-qualité-benchmarks-et-gouvernance-technique)
15. [Risques majeurs](#16-risques-majeurs-et-mesures-de-maîtrise)
16. [Innovations propriétaires](#17-innovations-propriétaires)
17. [Principes non négociables](PRINCIPLES.md)
18. [Références techniques](#19-références-techniques-de-fondation)
19. [Ordre de construction](../../roadmap/ROADMAP.md#ordre-de-priorité-technique)

## Résumé

TORKITT est un framework universel, modulaire et polyglotte, dont le noyau est
développé en Rust. Il ne cherche pas à remplacer tous les langages ou toutes les
technologies : il cherche à les faire fonctionner ensemble au sein d'une
architecture cohérente.

**Principe directeur** : TORKITT doit unifier la manière de concevoir les
applications sans imposer une seule manière de les implémenter.

**Conseil stratégique** : une seule architecture applicative, plusieurs
langages, plusieurs moteurs, plusieurs plateformes et plusieurs stratégies
d'exécution. Le premier résultat à rechercher est un petit système fonctionnel
qui prouve **UAG + UAC + TIR + Runtime + Polyglot**.

## 12. CLI officielle

La commande principale sera `torkitt`, avec l'alias court `tk` si celui-ci ne
crée pas de conflit.

| Commande | Fonction |
|---|---|
| `torkitt new` | Créer une application. |
| `torkitt init` | Initialiser un projet. |
| `torkitt add` | Ajouter un moteur ou une intégration. |
| `torkitt graph` | Inspecter l'UAG. |
| `torkitt contract` | Gérer les contrats UAC. |
| `torkitt check` | Vérifier l'application. |
| `torkitt dev` | Démarrer le mode développement. |
| `torkitt build` | Compiler l'application. |
| `torkitt test` | Exécuter les tests. |
| `torkitt run` | Lancer l'application. |
| `torkitt package` | Construire les artefacts distribuables. |
| `torkitt deploy` | Déployer l'application. |
| `torkitt doctor` | Diagnostiquer l'environnement. |

```bash
torkitt new my-app
cd my-app

torkitt add backend
torkitt add database
torkitt add security

torkitt check
torkitt dev
torkitt test
torkitt build --target linux-x86_64
```

La CLI orchestre les opérations sans embarquer la logique des moteurs.

## 15. Qualité, benchmarks et gouvernance technique

### 15.1 Objectifs de performance

L'affirmation « plus rapide que tous les frameworks » est un **objectif
d'ingénierie vérifiable**, pas une promesse marketing. TORKITT cherchera à être
compétitif ou supérieur aux meilleures solutions de chaque catégorie sur des
benchmarks reproductibles (ADR-016).

Métriques obligatoires : latence P50/P95/P99 ; débit (req/s) ; mémoire RSS ;
CPU ; temps de démarrage ; temps de compilation ; allocations mémoire ; débit
réseau ; temps de réponse des opérations de données ; coût d'exécution par
utilisateur ou par requête.

| Domaine | Comparaisons |
|---|---|
| Backend | Axum, Actix, Go, ASP.NET Core, Fastify |
| Enterprise | Spring Boot, Quarkus, Micronaut |
| Data | SQLx, Diesel, DataFusion, DuckDB |
| UI | React, Vue, Svelte, SolidJS, Flutter |
| Desktop | Tauri, Electron, Qt |
| Runtime | Tokio, Wasmtime, Cranelift |
| Compilation | rustc, LLVM, toolchains pertinents |

Chaque benchmark publie : code source, scripts, versions des outils,
configuration matérielle, résultats bruts, statistiques P50/P95/P99, conditions
d'exécution, limites et biais connus. Mêmes machines, mêmes données, versions
documentées.

### 15.2 CI/CD

La CI doit vérifier : compilation de toutes les crates, formatage, Clippy, tests
unitaires, tests d'intégration, vérification des dépendances, audit de sécurité,
tests de compatibilité, conformité des schémas, benchmarks sélectionnés.
L'état actuel est décrit dans [`.github/workflows/ci.yml`](../../../.github/workflows/ci.yml).

### 15.3 Gouvernance

Voir [GOVERNANCE.md](../../../GOVERNANCE.md).

## 16. Risques majeurs et mesures de maîtrise

| Risque | Mesure |
|---|---|
| Périmètre trop vaste | MVP strict et développement progressif. |
| Complexité du compilateur | IR propriétaire limitée aux besoins applicatifs. |
| Coût de l'interopérabilité | Standards, adaptateurs et priorisation des langages. |
| Abstraction UI trop lourde | Adaptateurs spécialisés et capacités natives conservées. |
| Dépendances complexes | Architecture en couches et règles Cargo. |
| Performances décevantes | Benchmarks dès les premières versions. |
| Vulnérabilités des plugins | Sandboxing et permissions minimales. |
| Incompatibilité des versions | Versionnement UAG/UAC et tests de conformité. |
| Explosion des coûts de maintenance | Réutilisation des écosystèmes et support par niveaux. |

## 17. Innovations propriétaires

| Innovation | Fonction | Priorité |
|---|---|---|
| **UAG** | Graphe universel de l'application | Fondamentale |
| **UAC** | Contrats indépendants des langages | Fondamentale |
| **TIR** | Représentation intermédiaire applicative | Fondamentale |
| **ARE** | Adaptation du runtime | Avancée |
| **UBP** | Planification intelligente des builds | Avancée |
| **CSCE** | Compatibilité entre systèmes et écosystèmes | Avancée |

Ces innovations doivent être développées autour de problèmes réels. Il ne s'agit
pas de créer des noms propriétaires pour des fonctions déjà disponibles sans
apporter de différence technique.

## 19. Références techniques de fondation

Premières références d'implémentation (pas toutes des dépendances obligatoires) :

| Domaine | Référence |
|---|---|
| Langage principal | Rust |
| Asynchronisme | Tokio |
| HTTP | Axum |
| Compilation native | LLVM |
| Compilation JIT | Cranelift |
| WebAssembly / WASI | WebAssembly, WASI |
| Runtime WASM | Wasmtime |
| Graphisme | wgpu |
| Données | Apache DataFusion |
| Observabilité | OpenTelemetry |
| Contrats API | Protocol Buffers |
| API HTTP | OpenAPI |
