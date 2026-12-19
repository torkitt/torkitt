# Core Engine et monorepo

## Core Engine (E01)

Le Core fournit les fondations partagées : types, erreurs, configuration,
interfaces et primitives. Il ne dépend d'aucun moteur spécialisé et
n'impose aucune technologie particulière.

Crates prévues dans `crates/core/` :

| Crate | Rôle | Statut |
|---|---|---|
| `torkitt-core` | Primitives : identifiants, versions de schémas, constantes d'identité | ✅ Phase 0 |
| `torkitt-types` | Types fondamentaux partagés | Phase 1 |
| `torkitt-error` | Modèle d'erreurs et diagnostics | Phase 1 |
| `torkitt-config` | Configuration unifiée | Phase 1 |

## Organisation du monorepo

```
torkitt/
├── Cargo.toml              workspace (resolver 3, edition 2024)
├── rust-toolchain.toml
├── docs/                   tutorials, how-to, reference, explanation, adr, roadmap (Diátaxis)
├── crates/
│   ├── core/               torkitt-core, -types, -error, -config
│   ├── graph/              torkitt-graph, -graph-schema, -graph-validator, -graph-resolver
│   ├── contracts/          torkitt-contract, -contract-schema, -contract-validator, -contract-registry
│   ├── compiler/           torkitt-compiler, -lexer, -parser, -ast, -semantic, -type-checker, -ir, -optimizer, -codegen
│   ├── runtime/            torkitt-runtime, -runtime-native, -runtime-wasm, -runtime-async, -runtime-embedded
│   ├── engines/            backend, frontend, data, security, networking, workflow, graphics, ai, plugin, observability
│   ├── compatibility/      torkitt-ffi, -wasm, -python, -java, -js, -dotnet, -cpp
│   ├── build/  deployment/  platform/  tooling/
├── integrations/           rust, python, java, kotlin, cpp, c, dotnet, javascript, typescript, go, swift, php, ruby
├── schemas/                uag, uac, configuration, manifests
├── platforms/              linux, windows, macos, android, ios, web, embedded
├── templates/              backend, web, desktop, mobile, distributed
├── examples/               hello-world, rest-api, database, polyglot-app, wasm-app
├── benchmarks/             http, database, runtime, compiler, memory, interoperability
├── conformance/            uag, uac, compiler, runtime
├── tests/                  integration, compatibility, security, performance, regression
└── tools/                  scripts, generators, release, development
```

Tous les répertoires de premier niveau existent et contiennent un `README.md`
qui décrit leur rôle, leur contenu prévu et la phase concernée. Les membres du
workspace sont ajoutés au `Cargo.toml` racine au fur et à mesure de leur
implémentation.

## Conventions Cargo

- Toutes les métadonnées communes sont héritées de `[workspace.package]`.
- Les dépendances sont déclarées une seule fois dans `[workspace.dependencies]`.
- Les lints sont centralisés dans `[workspace.lints]` (`unsafe_code = "forbid"` par défaut).
- `Cargo.lock` est versionné ; les dépendances sont auditées par `cargo-deny` (`deny.toml`).
