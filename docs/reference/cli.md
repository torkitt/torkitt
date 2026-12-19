# CLI `torkitt`

> Statut : interface cible de la Phase 1. Les commandes ne sont pas encore
> implémentées.

Commande principale : `torkitt`. Alias court : `tk`, s'il ne crée pas de conflit.

## Synopsis

```text
torkitt [OPTIONS] <COMMAND>
```

## Commandes

| Commande | Fonction |
|---|---|
| `new <nom>` | Créer une application. |
| `init` | Initialiser un projet dans le dossier courant. |
| `add <moteur>` | Ajouter un moteur ou une intégration. |
| `graph` | Inspecter l'UAG. |
| `contract` | Gérer les contrats UAC. |
| `check` | Vérifier l'application. |
| `dev` | Démarrer le mode développement. |
| `build` | Compiler l'application. |
| `test` | Exécuter les tests. |
| `run` | Lancer l'application. |
| `package` | Construire les artefacts distribuables. |
| `deploy` | Déployer l'application. |
| `doctor` | Diagnostiquer l'environnement. |

## Options globales

| Option | Description |
|---|---|
| `-t`, `--target <TRIPLE>` | Plateforme cible (`linux-x86_64`, `wasm32-wasi`, ...). |
| `-m`, `--mode <MODE>` | `development`, `production`, `debug`, `portable`, `embedded`, `distributed`. |
| `-v`, `--verbose` | Augmente la verbosité (`-vv`, `-vvv`). |
| `-q`, `--quiet` | Supprime la sortie. |
| `-h`, `--help` | Affiche l'aide. |
| `-V`, `--version` | Affiche la version. |

## Modes de compilation

Voir [Compilateur hybride](../explanation/compiler/README.md#modes-de-compilation).
