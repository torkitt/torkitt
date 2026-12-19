# Roadmap

La priorité est de construire les fondations avant de multiplier les moteurs.
Les phases sont des jalons techniques ; leur durée sera estimée après découpage
des tâches et mesure de la capacité de développement.

| Phase | Nom | Livrable | Statut |
|---|---|---|---|
| 0 | Foundation | Dépôt propre, documenté et compilable | 🟡 En cours |
| 1 | Core & CLI | TORKITT crée, vérifie et exécute un projet simple | ⚪ |
| 2 | UAG & UAC | TORKITT comprend et valide une architecture applicative | ⚪ |
| 3 | Compiler & Runtime | Première compilation applicative fonctionnelle | ⚪ |
| 4 | Backend & Data | Application Backend complète | ⚪ |
| 5 | Polyglot Integration | Application utilisant au moins trois langages | ⚪ |
| 6 | UI & Graphics | Première application multi-interface | ⚪ |
| 7 | Production & Distribution | Version bêta pour projets réels | ⚪ |
| 8 | TORKITT 1.0 | Première version stable | ⚪ |

## Phase 0 : Foundation

- [x] Valider la Foundation Specification.
- [x] Créer le monorepo.
- [x] Définir les ADR (001 à 016).
- [x] Établir les conventions de code (rustfmt, clippy, lints workspace).
- [x] Définir les premiers schémas UAG/UAC formels (`schemas/`, brouillon v1).
- [x] Mettre en place la CI.
- [x] Créer les règles de contribution et de versionnement.

## Phase 1 : Core & CLI

Core Engine · types et erreurs · configuration · CLI (`torkitt`) · gestion des
modules · première application minimale · tests et documentation.

## Phase 2 (UAG) & UAC

Schémas UAG · construction des graphes · validation des dépendances · schémas
UAC · validation des contrats · registre des contrats · tests de conformité.

## Phase 3 : Compiler & Runtime

AST initial · analyse sémantique · TIR · optimisations initiales · backend
natif · runtime natif · compilation incrémentale initiale.

## Phase 4 : Backend & Data

HTTP · routing · middleware · sérialisation · PostgreSQL · SQLite · gestion des
entités · APIs générées à partir des contrats.

## Phase 5 : Polyglot Integration

C ABI · Python · Java · JavaScript · WebAssembly · RPC · tests d'interopérabilité.

## Phase 6 : UI & Graphics

UI Model · adaptateurs Web, Desktop, Mobile · Graphics Engine · événements et état.

## Phase 7 : Production & Distribution

Security Engine avancé · plugins · observabilité · packaging · Deployment
Engine · benchmarks · conformance suite · documentation complète.

## Phase 8 : TORKITT 1.0

API publique stabilisée · formats UAG/UAC versionnés · toolchains certifiés ·
CI multiplateforme · documentation complète · audit de sécurité · benchmarks
publiés · politique de compatibilité et de support.

## MVP 0.1

Il ne faut pas construire les 18 moteurs en même temps. Le MVP démontre que les
principes centraux fonctionnent ensemble.

| Composant | Fonctionnalités minimales |
|---|---|
| Core | Types, erreurs, configuration |
| CLI | new, init, check, dev, build, test, run |
| UAG | Application, module, service, dépendances |
| UAC | Contrats de fonctions et services |
| Compiler | Parsing, validation, IR initiale |
| Runtime | Exécution native |
| Backend | Serveur HTTP et routes |
| Data | SQLite et PostgreSQL |
| Security | Authentification et permissions initiales |
| Compatibility | Rust et premier adaptateur Python |
| Tests | Unitaires, intégration et benchmarks initiaux |

Démonstration attendue : le premier projet TORKITT devra pouvoir :

1. Déclarer une application.
2. Définir un service.
3. Définir un contrat.
4. Connecter une base de données.
5. Générer ou enregistrer une API.
6. Démarrer un serveur.
7. Exécuter des tests.
8. Appeler une implémentation écrite dans un autre langage.
9. Produire un artefact natif.

## Ordre de priorité technique

1. **Foundation & Repository** : spécifications, ADR, workspace Cargo, CI et conventions.
2. **Core Engine** : types, erreurs, configuration, interfaces et primitives.
3. **UAG & UAC** : modèle architectural universel et contrats.
4. **Compiler & TIR** : analyse, validation, représentation intermédiaire et génération.
5. **Native Runtime** : première exécution stable et mesurable.
6. **Backend & Data** : première catégorie d'applications réellement utilisables.
7. **Polyglot & UI** : extension vers les autres langages et interfaces.
8. **Advanced Engines** : IA, Graphics, Embedded, Distributed et Cloud.

On ne commence pas par les interfaces, les jeux, l'IA ou l'embarqué : on
commence par le mécanisme qui permettra à toutes ces technologies de coexister.
