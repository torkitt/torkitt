# ADR-001: Architecture polyglotte

## Status

Accepted — 19 décembre 2026

## Context

TORKITT vise tous les types d'applications. Aucun langage unique n'est le meilleur choix pour l'IA, le Web, l'embarqué, l'entreprise et les systèmes. Exiger une réécriture en Rust exclurait les écosystèmes existants.

## Decision

Rust est le langage principal du noyau. Les autres langages (C, C++, Python, Java, Kotlin, C#, JavaScript, TypeScript, Go, Swift, PHP, Ruby, liste extensible) sont des environnements d'exécution et d'intégration de premier ordre, connectés aux contrats UAC via C ABI/FFI, WASM Component Model, WASI, JNI, bindings Python/JS, RPC et adaptateurs de protocoles.

## Alternatives

- Mono-langage Rust : performance maximale mais adoption et réutilisation limitées.
- Runtime unique (JVM, .NET, WASM seul) : impose une VM et ses limites à tous les domaines.

## Consequences

+ Réutilisation des écosystèmes ; liberté des développeurs.
- Coût d'interopérabilité ; matrice de tests plus large ; chaque intégration doit documenter son niveau de compatibilité.

## Security Impact

Chaque frontière de langage est une frontière de confiance : validation des données aux interfaces, isolation possible (processus, WASM).

## Performance Impact

Les appels inter-langages ont un coût (marshalling, FFI) qui doit être mesuré par les benchmarks d'interopérabilité.

## Migration Strategy

Priorisation des langages : Rust puis Python (MVP), puis C ABI, Java, JavaScript, WASM (Phase 5).
