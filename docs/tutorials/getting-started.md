# Premiers pas : construire TORKITT et valider sa première application

Dans ce tutoriel, vous allez construire TORKITT depuis les sources, lancer ses
tests, puis écrire et valider votre première déclaration d'application et votre
premier contrat. Comptez une quinzaine de minutes.

## Prérequis

- Git.
- [rustup](https://rustup.rs/) (la bonne version de Rust est installée automatiquement).
- Python 3.10 ou plus récent.

## 1. Récupérer et construire le projet

```console
$ git clone https://github.com/torkitt/torkitt.git
$ cd torkitt
$ cargo build --workspace
```

La première commande `cargo` installe Rust 1.97.0, la version fixée par
`rust-toolchain.toml`.

## 2. Lancer les tests

```console
$ cargo test --workspace
```

Toutes les lignes `test result` doivent indiquer `ok`.

## 3. Installer le validateur de schémas

```console
$ python3 -m pip install jsonschema pyyaml
$ python3 tools/scripts/validate_schemas.py
```

La dernière ligne affiche `0 échec(s)`.

## 4. Déclarer votre application

Créez le fichier `examples/my-app/torkitt.yaml` :

```yaml
apiVersion: torkitt.dev/v1
kind: Application

metadata:
  name: my-app
  version: 0.1.0

spec:
  targets:
    - linux

  modules:
    - name: greeter
      language: rust

  services:
    - name: greeting-service
      implementation: greeter
      contract: greeting-contract
```

Relancez le validateur : la ligne `[+] examples/my-app/torkitt.yaml` apparaît.

## 5. Écrire le contrat du service

Créez `examples/my-app/greeting-contract.yaml` :

```yaml
apiVersion: torkitt.dev/v1
kind: Contract

metadata:
  name: greeting-contract
  version: 1.0.0

spec:
  service: GreetingService
  operations:
    - name: greet
      input:
        name: string
      output:
        type: string
      transport:
        - native
        - http
```

Pour le valider, copiez-le dans `conformance/uac/valid/` puis relancez le
validateur.

## 6. Provoquer une erreur

Dans `torkitt.yaml`, remplacez `name: my-app` par `name: My_App` et relancez le
validateur. Il signale que le nom doit être en kebab-case. Rétablissez la valeur.

## Ce que vous avez appris

- Construire et tester TORKITT.
- Décrire une application avec l'UAG et un service avec l'UAC.
- Valider ces fichiers contre les schémas officiels.

## Pour aller plus loin

- Comprendre le modèle : [UAG](../reference/uag/README.md) et [UAC](../reference/uac/README.md).
- Contribuer du code : [Ajouter une crate](../how-to/add-a-crate.md).
