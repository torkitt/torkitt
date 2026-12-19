# integrations/

SDK et adaptateurs par langage. TORKITT n'exige pas de réécrire un langage en
Rust : il connecte les implémentations existantes aux contrats UAC (ADR-001,
ADR-012).

La partie Rust des adaptateurs (FFI, bindings) vit dans `crates/compatibility/`.
Ce dossier contient la partie écrite **dans le langage cible** : SDK, génération
de code, tests et exemples.

| Dossier | Langage | Mécanisme | Phase | Statut |
|---|---|---|---|---|
| [`rust/`](rust/) | Rust | Natif (crates du workspace) | MVP (Phase 1) | Non commencé |
| [`python/`](python/) | Python | Bindings natifs (PyO3) ou processus séparé via RPC | MVP (Phase 5, premier adaptateur) | Non commencé |
| [`c/`](c/) | C | C ABI / FFI | Phase 5 | Non commencé |
| [`cpp/`](cpp/) | C++ | C ABI / FFI (via une couche C) | Phase 5 | Non commencé |
| [`java/`](java/) | Java | JNI ou RPC (gRPC) | Phase 5 | Non commencé |
| [`kotlin/`](kotlin/) | Kotlin | JNI (JVM) ou bindings natifs Kotlin/Native | Phase 5 / 6 | Non commencé |
| [`dotnet/`](dotnet/) | C# / .NET | P/Invoke (C ABI) ou RPC | Phase 5+ | Non commencé |
| [`javascript/`](javascript/) | JavaScript | WebAssembly + bindings JS, N-API pour Node.js | Phase 5 | Non commencé |
| [`typescript/`](typescript/) | TypeScript | Comme JavaScript, avec types générés depuis les contrats | Phase 5 | Non commencé |
| [`go/`](go/) | Go | RPC (gRPC) ou cgo via C ABI | Phase 5+ | Non commencé |
| [`swift/`](swift/) | Swift | C ABI / FFI | Phase 6 | Non commencé |
| [`php/`](php/) | PHP | RPC (HTTP/gRPC) ou extension FFI | Phase 5+ | Non commencé |
| [`ruby/`](ruby/) | Ruby | RPC (HTTP/gRPC) ou extension FFI | Phase 5+ | Non commencé |

## Ordre de priorité

1. Rust (natif) et Python : périmètre du MVP 0.1.
2. C ABI, Java, JavaScript, WebAssembly, RPC : Phase 5.
3. Les autres langages ensuite, selon la demande.

## Ajouter un langage

1. Créer `integrations/<langage>/README.md` sur le modèle des dossiers existants.
2. Choisir le mécanisme : FFI, WASM Component Model, bindings, runtime dédié ou RPC.
3. Documenter le niveau de compatibilité et ajouter les tests dans `tests/compatibility/`.
