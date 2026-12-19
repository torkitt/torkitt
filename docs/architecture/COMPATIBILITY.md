# Universal Compatibility Layer

La couche de compatibilité connecte le noyau aux écosystèmes externes. Elle est
indépendante des autres moteurs (ADR-012).

## Mécanismes d'interopérabilité

1. C ABI / FFI — connexion native.
2. WASM Component Model — composants portables.
3. WASI — environnement d'exécution WebAssembly.
4. JNI — intégration Java et Kotlin.
5. Python bindings.
6. JavaScript bindings (Web et Node.js).
7. RPC — communication entre processus et services.
8. Protocol adapters — protocoles externes.

Chaque intégration aura un **niveau de compatibilité documenté**.

## Plateformes

| Plateforme | Niveau cible initial |
|---|---|
| Linux x86-64 | Tier A |
| Linux ARM64 | Tier A |
| Windows x86-64 | Tier A |
| macOS Apple Silicon | Tier A |
| WebAssembly | Tier A |
| macOS Intel | Tier B |
| Android ARM64 | Tier B |
| iOS ARM64 | Tier B |
| Embedded Linux | Tier B |
| BSD | Tier C |
| Microcontrôleurs | Tier C |

- **Tier A** : tests automatisés, documentation, CI et support officiel.
- **Tier B** : support fonctionnel avec limites documentées.
- **Tier C** : expérimental.

Ces niveaux sont des **objectifs**, pas des certifications déjà obtenues.

## Matériel

Prise en charge progressive : x86-64, ARM64, RISC-V, SIMD, GPU via des API
adaptées (wgpu, Vulkan, WebGPU), environnements à mémoire limitée, périphériques
embarqués. Le support GPU s'appuie sur des technologies spécialisées plutôt que
sur un moteur matériel propriétaire.
