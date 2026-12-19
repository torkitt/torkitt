# Runtime

Le runtime exécute les applications construites par TORKITT et s'adapte à leur
taille et à leur nature.

## Quatre modèles d'exécution

| Mode | Utilisation |
|---|---|
| **Modular Monolith** (défaut, ADR-011) | Application intégrée en un seul processus. |
| Multi-process | Services isolés dans plusieurs processus. |
| Distributed | Services répartis sur plusieurs machines. |
| Embedded | Environnements à ressources limitées. |

Le monolithe modulaire évite d'imposer une architecture distribuée aux petits
projets ; la séparation en processus ou services se fait progressivement, sans
réécriture.

## Adaptive Runtime Engine — ARE

L'ARE sélectionne et adapte les stratégies d'exécution selon : ressources
matérielles, type de charge, contraintes mémoire, nombre de tâches, besoins
réseau, contraintes de latence, capacités de l'OS.

Exemple : Tokio sur un serveur Linux, Wasmtime pour un plugin portable, un
runtime spécialisé sur un appareil embarqué.

**Invariant** : l'ARE ne modifie jamais la sémantique de l'application. Il
choisit uniquement parmi les stratégies compatibles avec les contrats et
contraintes déclarés.

## Crates prévues

`torkitt-runtime`, `torkitt-runtime-native`, `torkitt-runtime-wasm`,
`torkitt-runtime-async`, `torkitt-runtime-embedded`.
