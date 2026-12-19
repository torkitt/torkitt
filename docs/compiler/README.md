# Compilateur hybride

> Architecture technique prioritaire (ADR-003, ADR-008, ADR-009).

Le compilateur n'est pas un simple wrapper autour de `rustc`. Il possède sa
propre chaîne de compilation applicative, ses règles sémantiques et son système
d'optimisation, mais il **réutilise** les compilateurs et backends existants.

## Pipeline

```
Application Source        Rust · Python · Java · TypeScript · Configuration
        │
Frontend Parsers          Parsing · AST · Metadata
        │
UAG + UAC Resolution      Graph construction · Contract linking
        │
Semantic Analysis         Type checking · Dependency analysis · Validation
        │
TIR                       Typed IR · Graph IR · Execution IR
        │
Optimization Pipeline     Inlining · DCE · Scheduling · Specialization
        │
  ┌─────────────┬──────────────┬─────────────┬────────────────────┐
LLVM / Native  Cranelift/JIT  WASM / WASI   External Toolchains
        │
Platform Artifacts        Linux · Windows · macOS · Android · iOS · Web · Embedded
```

## Composants

| Composant | Responsabilité | Crate prévue |
|---|---|---|
| Lexer | Analyse lexicale des sources prises en charge. | `torkitt-lexer` |
| Parser | Construction des arbres syntaxiques. | `torkitt-parser` |
| AST Manager | Gestion des représentations syntaxiques. | `torkitt-ast` |
| Graph Resolver | Construction et résolution de l'UAG. | `torkitt-graph-resolver` |
| Contract Resolver | Vérification et liaison des UAC. | `torkitt-contract-validator` |
| Type Checker | Vérification des types. | `torkitt-type-checker` |
| Semantic Analyzer | Analyse sémantique. | `torkitt-semantic` |
| Dependency Analyzer | Analyse des dépendances. | `torkitt-semantic` |
| TIR Generator | Génération de l'IR TORKITT. | `torkitt-ir` |
| Optimizer | Optimisations intermédiaires. | `torkitt-optimizer` |
| Backend Manager | Sélection des backends. | `torkitt-codegen` |
| Artifact Builder | Génération des artefacts. | `torkitt-codegen` |

TORKITT n'implémente pas un lexer ou un parser universel pour chaque langage :
les compilateurs et parseurs spécifiques fournissent leurs AST ou métadonnées
via des adaptateurs.

## TORKITT Intermediate Representation — TIR

IR indépendante du langage source et de la plateforme cible. Elle contient :
types, fonctions, appels, opérations, blocs de contrôle, dépendances,
métadonnées, contraintes, provenance et opérations de communication entre
composants.

| Sous-représentation | Contenu |
|---|---|
| **TIR-Graph** | Modules, services, composants et dépendances. |
| **TIR-Logic** | Opérations, fonctions, types et flux de contrôle. |
| **TIR-Execution** | Tâches, événements, communications et contraintes d'exécution. |

Cette séparation permet d'optimiser chaque niveau sans confondre les
responsabilités.

## Backends

| Backend | Technologie de référence | Utilisation |
|---|---|---|
| Native | LLVM / rustc | Exécutables natifs |
| JIT | Cranelift | Compilation dynamique |
| WASM | LLVM / Wasmtime / WASI | Web et environnements portables |
| JVM | Java toolchain | Écosystème Java/Kotlin |
| .NET | Roslyn / .NET SDK | Écosystème C# |
| Python | CPython / extension bindings | IA, données, scripts |
| JS | TypeScript / JS toolchain | Web et Node.js |
| Embedded | LLVM / GCC / Rust | Matériel embarqué |

TORKITT ne prétend pas compiler chaque langage vers chaque cible dès la première
version. Il distingue :

1. compilation directe par TORKITT ;
2. compilation déléguée à un toolchain externe ;
3. intégration par FFI ;
4. exécution par runtime dédié ;
5. communication à distance via RPC.

## Modes de compilation

| Mode | Objectif |
|---|---|
| Development | Compilation rapide et diagnostic détaillé. |
| Production | Optimisation maximale et réduction des artefacts. |
| Debug | Symboles et informations de diagnostic. |
| Portable | Cibles multiplateformes compatibles. |
| Embedded | Contraintes mémoire et matériel. |
| Distributed | Construction des composants d'un système distribué. |

## Optimisations prévues (progressives)

Dead-code elimination · constant folding · function inlining · LTO · SIMD ·
exécution parallèle · optimisation du layout mémoire · réduction des
allocations · compilation incrémentale (ADR-015) · exécution cache-aware ·
spécialisation · PGO.

Une optimisation n'est activée que lorsqu'elle est correcte pour le langage, le
runtime et la cible concernés. Toute optimisation préserve la sémantique.
