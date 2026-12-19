# benchmarks/

Benchmarks reproductibles de TORKITT (ADR-016). Toute affirmation de
performance du projet doit renvoyer à un benchmark de ce dossier.

## Règles de publication

Chaque benchmark publie :

- le code source et les scripts de test ;
- les versions des outils (Rust, toolchains, frameworks comparés) ;
- la configuration matérielle (CPU, mémoire, OS, noyau) ;
- les résultats bruts ;
- les statistiques P50, P95 et P99 ;
- les conditions d'exécution (charge, durée, préchauffage) ;
- les limites et biais connus.

Les comparaisons utilisent les mêmes machines, les mêmes données et des versions
documentées.

## Métriques

Latence P50/P95/P99 · débit (req/s) · mémoire RSS · CPU · temps de démarrage ·
temps de compilation · allocations · débit réseau · temps des opérations de
données · coût par requête ou par utilisateur.

## Dossiers

| Dossier | Mesure | Comparaisons prévues | Statut |
|---|---|---|---|
| [`core/`](core/) | Primitives du Core (micro-benchmarks Criterion) | référence interne | ✅ Actif |
| [`http/`](http/) | Serveur HTTP, routage, middleware | Axum, Actix, Go, ASP.NET Core, Fastify, Spring Boot | Phase 4 |
| [`database/`](database/) | Requêtes, ORM, fédération | SQLx, Diesel, DataFusion, DuckDB | Phase 4 |
| [`runtime/`](runtime/) | Ordonnancement, démarrage, WASM | Tokio, Wasmtime | Phase 3 |
| [`compiler/`](compiler/) | Temps de compilation, taille des artefacts | rustc, LLVM | Phase 3 |
| [`memory/`](memory/) | RSS, allocations | toutes catégories | Phase 3 |
| [`interoperability/`](interoperability/) | Coût des appels entre langages (FFI, WASM, RPC) | appels natifs | Phase 5 |

## Lancer

```console
$ cargo bench -p torkitt-bench-core
```

Les rapports HTML de Criterion sont écrits dans `target/criterion/`.

## Premières mesures (référence indicative)

Mesures locales de `benchmarks/core`, machine de développement non contrôlée,
Rust 1.97.0, profil `bench`. Elles servent de point de départ, pas de résultat
publié.

| Benchmark | Temps médian |
|---|---|
| `identifier/parse_valid` | ~36 ns |
| `identifier/parse_invalid` | ~10 ns |
| `schema_version/parse` | ~30 ns |
| `schema_version/is_compatible_with` | ~1 ns |
