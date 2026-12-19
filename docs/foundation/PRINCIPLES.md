# Principes non négociables

1. Rust reste le langage du noyau.
2. Les langages complémentaires sont des citoyens de première classe dans le modèle polyglotte.
3. Aucun moteur ne doit rendre le Core dépendant d'une technologie particulière.
4. L'UAG et l'UAC doivent être documentés et versionnés.
5. Le compilateur doit posséder une vraie logique d'analyse et d'optimisation.
6. Les toolchains existants doivent être réutilisés lorsqu'ils sont pertinents.
7. Les adaptateurs doivent être remplaçables.
8. Les applications simples doivent rester simples.
9. Les applications distribuées doivent pouvoir évoluer sans réécriture architecturale complète.
10. La sécurité doit être intégrée dès la conception.
11. Les performances doivent être mesurées et publiées.
12. La compatibilité doit être prouvée par des tests.
13. Les API publiques doivent être stables et prévisibles.
14. Le projet ne doit pas sacrifier la maintenabilité à la recherche de performances marginales.

## Règles d'architecture obligatoires

1. Le Core ne dépend d'aucun moteur spécialisé.
2. Les moteurs communiquent par des contrats définis.
3. Aucun moteur ne doit imposer son propre format de configuration à l'ensemble du framework.
4. Les intégrations externes sont encapsulées dans des adaptateurs.
5. Les dépendances entre moteurs doivent être explicites.
6. Les fonctionnalités optionnelles ne doivent pas alourdir le runtime minimal.
7. Les modules doivent pouvoir être compilés et testés indépendamment.
8. Les interfaces publiques doivent être versionnées.
9. Le système doit permettre plusieurs stratégies d'exécution.
10. Toute optimisation doit préserver la sémantique du programme.
