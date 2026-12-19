# Les 18 moteurs

| ID | Moteur | Responsabilité | Phase |
|---|---|---|---|
| E01 | Core Engine | Fondations et primitives. | 1 |
| E02 | Graph Engine | Universal Application Graph. | 2 |
| E03 | Contract Engine | Universal Application Contract. | 2 |
| E04 | Compiler Engine | Compilation et optimisation. | 3 |
| E05 | Runtime Engine | Exécution des applications. | 3 |
| E06 | Backend Engine | APIs, services, middleware. | 4 |
| E07 | UI Engine | Interfaces Web, Desktop, Mobile. | 6 |
| E08 | Data Engine | Bases de données et fédération. | 4 |
| E09 | Security Engine | Identité, accès et sécurité. | 4 → 7 |
| E10 | Networking Engine | Réseau et protocoles. | 4 |
| E11 | Workflow Engine | Tâches, événements et orchestration. | 7+ |
| E12 | Graphics Engine | 2D, 3D, rendu et GPU. | 6 |
| E13 | AI Engine | IA, ML et intégration des modèles. | 8+ |
| E14 | Plugin Engine | Extensions et composants externes. | 7 |
| E15 | Compatibility Engine | Langages et plateformes. | 5 |
| E16 | Build Engine | Construction et packaging. | 3 → 7 |
| E17 | Deployment Engine | Déploiement et distribution. | 7 |
| E18 | Observability Engine | Logs, métriques, traces et diagnostic. | 7 |

Les tests, le profiling, la documentation et la sécurité transversale sont des
**capacités communes** plutôt que des moteurs isolés.

## Règles

- Chaque moteur communique avec les autres par des contrats définis (UAC internes).
- Chaque moteur doit pouvoir être compilé et testé indépendamment.
- Un moteur optionnel ne doit pas alourdir le runtime minimal (features Cargo).
- Aucun moteur n'impose son format de configuration au framework.
