# platforms/

Code et configuration propres à chaque plateforme cible : packaging, intégration
système, scripts de construction croisée.

| Dossier | Plateforme | Niveau cible |
|---|---|---|
| [`linux/`](linux/) | Linux x86-64 et ARM64 | Tier A |
| [`windows/`](windows/) | Windows x86-64 | Tier A |
| [`macos/`](macos/) | macOS Apple Silicon (Tier A), Intel (Tier B) | Tier A / B |
| [`web/`](web/) | WebAssembly (navigateur, WASI) | Tier A |
| [`android/`](android/) | Android ARM64 | Tier B |
| [`ios/`](ios/) | iOS ARM64 | Tier B |
| [`embedded/`](embedded/) | Embedded Linux (Tier B), microcontrôleurs (Tier C) | Tier B / C |

Les niveaux sont des objectifs, pas des certifications. Voir
[docs/architecture/COMPATIBILITY.md](../docs/explanation/architecture/COMPATIBILITY.md).
