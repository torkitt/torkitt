<p align="center">
  <img src="assets/torkitt-logo.svg" alt="Logo TORKITT : T en marteau de foudre" width="180">
</p>

```text
▐█████████████▌
▐██▌ ▀▀▀▀▀ ▐██▌   ████████╗  ██████╗  ██████╗  ██╗  ██╗ ██╗ ████████╗ ████████╗
▐█████████████▌   ╚══██╔══╝ ██╔═══██╗ ██╔══██╗ ██║ ██╔╝ ██║ ╚══██╔══╝ ╚══██╔══╝
      ▟█▛            ██║    ██║   ██║ ██████╔╝ █████╔╝  ██║    ██║       ██║
     ▟█▛▄▄           ██║    ██║   ██║ ██╔══██╗ ██╔═██╗  ██║    ██║       ██║
       ▟▛            ██║    ╚██████╔╝ ██║  ██║ ██║  ██╗ ██║    ██║       ██║
      ▟▛             ╚═╝     ╚═════╝  ╚═╝  ╚═╝ ╚═╝  ╚═╝ ╚═╝    ╚═╝       ╚═╝
     ▝

   [ Technology Orchestration · Runtime · Knowledge · Integration · Transformation ]
              Universal Application Framework  ::  Build Beyond Limits.
```

<p align="center">
  <a href="https://github.com/torkitt/torkitt/actions/workflows/ci.yml"><img src="https://github.com/torkitt/torkitt/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <img src="https://img.shields.io/badge/version-0.1.0--dev-367BF0" alt="Version">
  <img src="https://img.shields.io/badge/core-Rust-B7410E?logo=rust" alt="Rust">
  <img src="https://img.shields.io/badge/phase-0%20Foundation-orange" alt="Phase">
  <img src="https://img.shields.io/badge/licence-Apache--2.0%20OR%20MIT-blue" alt="Licence">
  <img src="https://img.shields.io/badge/platform-linux%20%7C%20windows%20%7C%20macos%20%7C%20wasm-lightgrey" alt="Plateformes">
</p>

---

## [*] Description

**TORKITT** est un framework universel, modulaire et polyglotte dont le noyau est
écrit en Rust. Il **décrit, compile, exécute, connecte et déploie** tous types
d'applications à partir d'un modèle architectural commun : Web, Desktop, Mobile,
Backend, Cloud, Embarqué, Graphics, IA.

| Champ | Valeur |
|---|---|
| **Nom** | `torkitt` (alias `tk`) |
| **Version** | 0.1.0-dev |
| **Catégorie** | Development platform · Compiler · Runtime · Interop |
| **Noyau** | Rust (edition 2024) |
| **Langages connectés** | Rust · C · C++ · Python · Java · Kotlin · C# · JS · TS · Go · Swift · PHP · Ruby |
| **Cibles** | Linux · Windows · macOS · Android · iOS · WebAssembly · Embedded |
| **Licence** | Apache-2.0 OR MIT |
| **Dépôt** | https://github.com/torkitt/torkitt |

```text
[+] UAG   Universal Application Graph     la structure de l'application
[+] UAC   Universal Application Contract  les interfaces entre composants
[+] TIR   TORKITT Intermediate Repr.      l'IR du compilateur hybride
[+] ARE   Adaptive Runtime Engine         la stratégie d'exécution adaptée
```

> [!WARNING]
> **Phase 0 : Foundation.** Le dépôt contient la spécification, les ADR et le
> noyau minimal `torkitt-core`. La CLI ci-dessous est l'**interface cible** de la
> Phase 1 : elle n'est pas encore exécutable.

---

## [*] Installation

### Depuis les sources

```console
root@kali:~# git clone https://github.com/torkitt/torkitt.git
root@kali:~# cd torkitt
root@kali:~/torkitt# cargo build --release --workspace
root@kali:~/torkitt# cargo test --workspace
```

La version de Rust est fixée par `rust-toolchain.toml` et installée
automatiquement par `rustup`.

### Paquets (prévu)

```console
root@kali:~# cargo install torkitt-cli        # Phase 1
root@kali:~# sudo apt install torkitt         # Phase 7
```

---

## [*] Usage

```console
root@kali:~# torkitt -h

TORKITT 0.1.0 :: Universal Application Framework

Usage: torkitt [OPTIONS] <COMMAND>

Commands:
  new        Create a new application
  init       Initialize a project in the current directory
  add        Add an engine or an integration
  graph      Inspect the Universal Application Graph (UAG)
  contract   Manage Universal Application Contracts (UAC)
  check      Validate the application
  dev        Start development mode
  build      Compile the application
  test       Run the tests
  run        Run the application
  package    Build distributable artifacts
  deploy     Deploy the application
  doctor     Diagnose the environment
  help       Print this message or the help of a command

Options:
  -t, --target <TRIPLE>   Target platform (linux-x86_64, wasm32-wasi, ...)
  -m, --mode <MODE>       development | production | debug | portable | embedded | distributed
  -v, --verbose           Increase verbosity (-vv, -vvv)
  -q, --quiet             Silence output
  -h, --help              Print help
  -V, --version           Print version
```

### Exemples

```console
root@kali:~# torkitt new agri-platform
[+] Creating application 'agri-platform'
[+] Writing torkitt.yaml (apiVersion: torkitt.dev/v1)

root@kali:~# cd agri-platform
root@kali:~/agri-platform# torkitt add backend
root@kali:~/agri-platform# torkitt add database
root@kali:~/agri-platform# torkitt add security

root@kali:~/agri-platform# torkitt check
[*] Resolving UAG ........................ ok
[*] Linking UAC contracts ................ ok
[*] Checking permissions ................. ok

root@kali:~/agri-platform# torkitt build --target linux-x86_64 --mode production
root@kali:~/agri-platform# torkitt run
```

Sorties illustratives de la CLI cible.

---

## [*] Architecture

```text
 ┌───────────────────────────────────────────────────────────────┐
 │ 1  Application Layer     déclaration de l'application          │
 │ 2  Universal Graph       UAG                                    │
 │ 3  Contract Layer        UAC                                    │
 │ 4  Compiler Layer        parsing · sémantique · TIR · optim.    │
 │ 5  Engine Layer          E01..E18 (backend, UI, data, ...)      │
 │ 6  Runtime Layer         natif · WASM · distribué · embarqué    │
 │ 7  Platform Layer        OS · matériel · cloud                  │
 └───────────────────────────────────────────────────────────────┘
        │                │                 │                │
   LLVM / Native   Cranelift / JIT    WASM / WASI    Toolchains externes
```

Détails : [docs/architecture](docs/explanation/architecture/OVERVIEW.md) ·
[compilateur](docs/explanation/compiler/README.md) · [UAG](docs/reference/uag/README.md) ·
[UAC](docs/reference/uac/README.md) · [ADR](docs/adr/README.md).

---

## [*] Roadmap

```text
[■] Phase 0  Foundation               spécification · ADR · workspace · CI
[ ] Phase 1  Core & CLI               torkitt new / check / run
[ ] Phase 2  UAG & UAC                graphes et contrats validés
[ ] Phase 3  Compiler & Runtime       TIR · backend natif
[ ] Phase 4  Backend & Data           HTTP · PostgreSQL · SQLite
[ ] Phase 5  Polyglot Integration     C ABI · Python · Java · JS · WASM
[ ] Phase 6  UI & Graphics            Web · Desktop · Mobile · GPU
[ ] Phase 7  Production               plugins · observabilité · déploiement
[ ] Phase 8  TORKITT 1.0              API stable · benchmarks publiés
```

Voir [docs/roadmap/ROADMAP.md](docs/roadmap/ROADMAP.md).

---

## [*] Documentation

Organisée selon [Diátaxis](https://diataxis.fr/) : [index complet](docs/README.md).

| Type | Point d'entrée |
|---|---|
| Tutoriels | [Premiers pas](docs/tutorials/getting-started.md) |
| Guides pratiques | [docs/how-to](docs/how-to/README.md) |
| Référence | [UAG](docs/reference/uag/README.md) · [UAC](docs/reference/uac/README.md) · [CLI](docs/reference/cli.md) · [Glossaire](docs/reference/GLOSSARY.md) |
| Explications | [Spécification fondatrice](docs/explanation/foundation/FOUNDATION.md) · [Architecture](docs/explanation/architecture/OVERVIEW.md) |
| Décisions | [ADR](docs/adr/README.md) · [Roadmap](docs/roadmap/ROADMAP.md) |
| Projet | [CONTRIBUTING](CONTRIBUTING.md) · [GOVERNANCE](GOVERNANCE.md) · [SECURITY](SECURITY.md) |

---|---|
| Spécification fondatrice | [docs/foundation/FOUNDATION.md](docs/explanation/foundation/FOUNDATION.md) |
| Vision · Principes · Glossaire | [VISION](docs/explanation/foundation/VISION.md) · [PRINCIPLES](docs/explanation/foundation/PRINCIPLES.md) · [GLOSSARY](docs/reference/GLOSSARY.md) |
| Contribuer | [CONTRIBUTING.md](CONTRIBUTING.md) |
| Gouvernance | [GOVERNANCE.md](GOVERNANCE.md) |
| Sécurité | [SECURITY.md](SECURITY.md) |

---

## [*] Licence

Double licence au choix : [Apache-2.0](LICENSE-APACHE) ou [MIT](LICENSE-MIT).

```text
[!] TORKITT est en développement actif. Les API, formats UAG/UAC et commandes
    peuvent changer avant la version 1.0. Aucun niveau de compatibilité n'est
    encore certifié.
```

<p align="center"><b>TORKITT</b> :: Build Beyond Limits.</p>
