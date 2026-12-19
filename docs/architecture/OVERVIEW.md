# Architecture globale

## Les sept couches

```
┌──────────────────────────────────────────────┐
│ 1. Application Layer   déclaration de l'app   │
├──────────────────────────────────────────────┤
│ 2. Universal Graph     UAG                    │
├──────────────────────────────────────────────┤
│ 3. Contract Layer      UAC                    │
├──────────────────────────────────────────────┤
│ 4. Compiler Layer      analyse, TIR, optim.   │
├──────────────────────────────────────────────┤
│ 5. Engine Layer        Backend, UI, Data, …   │
├──────────────────────────────────────────────┤
│ 6. Runtime Layer       natif, WASM, distribué │
├──────────────────────────────────────────────┤
│ 7. Platform Layer      OS, matériel, cloud    │
└──────────────────────────────────────────────┘
```

| Couche | Responsabilité |
|---|---|
| 1. Application Layer | Déclaration de l'application et de ses fonctionnalités. |
| 2. Universal Graph Layer | Représentation globale de l'application avec UAG. |
| 3. Contract Layer | Définition des interfaces et échanges avec UAC. |
| 4. Compiler Layer | Analyse, transformation et optimisation. |
| 5. Engine Layer | Backend, UI, Data, Security, Graphics, AI, etc. |
| 6. Runtime Layer | Exécution native, WASM, distribuée ou embarquée. |
| 7. Platform Layer | OS, matériel, cloud et infrastructures externes. |

## Modèle polyglotte (ADR-001)

| Langage | Domaines privilégiés |
|---|---|
| Rust | Core, Runtime, Compiler, Networking, Systems |
| C | Embedded, FFI, OS integration |
| C++ | Graphics, Gaming, High-performance libraries |
| Python | AI, ML, Data Science, Automation |
| Java | Enterprise, Backend, JVM ecosystem |
| Kotlin | Android, JVM, Multiplatform |
| C# | Desktop, Enterprise, .NET |
| JavaScript | Web, Runtime integrations |
| TypeScript | Web applications, APIs, tooling |
| Go | Cloud, Infrastructure, Distributed systems |
| Swift | Apple platforms |
| PHP / Ruby | Web ecosystem |

Liste extensible. TORKITT n'exige pas de réécrire chaque langage en Rust : il
connecte les implémentations existantes à ses contrats communs.

## Modèle multi-interface (ADR-002)

```
            TORKITT Application UI Model
   Composants · Événements · Navigation · State · Styles
                          │
  ┌─────────┬─────────┬───┴─────┬─────────┬──────────┬────────┐
  Web       Desktop   Mobile    Native    Graphics   Custom
  React     Tauri     Android   Rust      wgpu       Adaptateurs
  Vue       Qt        iOS       C         Vulkan     propriétaires
  Svelte    Native    Flutter   C++       WebGPU
  WASM
```

Chaque adaptateur conserve les capacités spécifiques de sa plateforme. Une
abstraction commune ne signifie pas que toutes les interfaces ont le même rendu.

## Règles de dépendance

| Groupe | Peut dépendre de |
|---|---|
| `core` | Rien d'autre dans TORKITT. |
| `graph` | `core` |
| `contracts` | `core` et ses schémas |
| `compiler` | `core`, `graph`, `contracts` |
| `runtime` | `core` et les artefacts/contrats nécessaires |
| `engines/*` | Interfaces publiques du Core (et contrats) |
| `compatibility` | `core`, `contracts` ; fournit les adaptateurs vers l'extérieur |
| `cli` | Orchestration uniquement, sans logique de moteur |

Ces règles seront contrôlées par des tests d'architecture en CI.

## Pour aller plus loin

- [CORE.md](CORE.md) — Core Engine et organisation du monorepo
- [ENGINES.md](ENGINES.md) — les 18 moteurs
- [RUNTIME.md](RUNTIME.md) — modèles d'exécution et ARE
- [COMPATIBILITY.md](COMPATIBILITY.md) — plateformes et interopérabilité
- [SECURITY.md](SECURITY.md) — sécurité transversale
