# Lancer et publier un benchmark

## Lancer les benchmarks existants

```console
$ cargo bench -p torkitt-bench-core
```

Les rapports HTML sont écrits dans `target/criterion/`.

## Ajouter un benchmark

1. Placez-le dans le dossier du domaine mesuré sous [`benchmarks/`](../../benchmarks/README.md).
2. Pour du Rust, utilisez Criterion avec `harness = false`, comme dans `benchmarks/core`.
3. Ajoutez la crate aux membres du workspace avec `publish = false`.

## Publier un résultat (ADR-016)

Un résultat n'est publiable qu'avec :

- le code source et les scripts ;
- les versions des outils ;
- la configuration matérielle ;
- les résultats bruts ;
- les statistiques P50, P95 et P99 ;
- les conditions d'exécution ;
- les limites et biais connus.

Les comparaisons avec d'autres frameworks utilisent la même machine, les mêmes
données et des versions documentées.
