# Gouvernance

## Rôles

| Rôle | Responsabilités |
|---|---|
| **Mainteneur principal** | Vision, arbitrage final, publication des versions. |
| **Mainteneurs** | Revue et fusion des pull requests, tri des issues, gardiens des ADR. |
| **Contributeurs** | Toute personne qui propose du code, de la documentation ou des idées. |

Mainteneur principal actuel : [@ivan-14-dev](https://github.com/ivan-14-dev).

## Prise de décision

- Les changements ordinaires sont fusionnés après une revue approuvée et une CI verte.
- Les changements qui affectent **les API publiques, le modèle UAG/UAC, la TIR ou les règles d'interopérabilité** exigent :
  1. une proposition technique (issue ou discussion) ;
  2. un ADR si une décision architecturale change ([docs/adr](docs/adr/README.md)) ;
  3. une revue de code ;
  4. des tests de conformité ;
  5. une documentation de migration lorsque nécessaire.
- Une décision **Accepted** ne peut être modifiée qu'au moyen d'un nouvel ADR qui la remplace (*Superseded*), après analyse de ses conséquences.

## Versionnement

- Les crates suivent [SemVer](https://semver.org/). Avant 1.0, une version mineure peut contenir des ruptures, documentées dans `CHANGELOG.md`.
- Les formats UAG et UAC portent leur propre `apiVersion` (`torkitt.dev/v1`, …) et sont versionnés indépendamment des crates.
- Les contrats UAC suivent les règles de compatibilité décrites dans [docs/uac](docs/reference/uac/README.md#compatibilité-des-versions).

## Évolution de la gouvernance

Ce modèle est volontairement léger pour la Phase 0. Il sera révisé par ADR
lorsque le projet comptera plusieurs mainteneurs actifs.
