# Universal Application Graph (UAG)

> Innovation centrale de TORKITT (ADR-006). Statut : **brouillon de spécification**, schéma non stabilisé.

L'UAG est la représentation structurelle centrale de chaque application. Il
permet à TORKITT de comprendre une application **indépendamment du langage**
utilisé pour son implémentation.

## Pourquoi

Les frameworks traditionnels décrivent avec des modèles différents les
composants UI, les services, les entités, les APIs, les autorisations, les
événements, les workflows et les dépendances. TORKITT les représente dans un
graphe commun.

Exemple : une application de gestion agricole peut contenir un composant Web,
une application Android, un service Java, un moteur d'analyse Python, une base
PostgreSQL, un système de notifications et un service d'authentification. L'UAG
décrit leurs relations sans imposer un langage unique.

## Structure conceptuelle

```
                    Application Node
              Root · Metadata · Configuration
                           │
   ┌──────────┬────────────┼────────────┬───────────┬───────────┐
 UI Nodes  Service Nodes  Data Nodes  Contract   Security   Workflow
 Screens   Business       Entities    Nodes      Nodes      Nodes
 Components logic, APIs   Databases   In/Out     Policies   Events, tasks
                           │
              Dependency and Execution Graph
        Relationships · Ordering · Constraints · Targets
```

## Nœuds

Chaque nœud possède : identifiant unique · type · nom · version de schéma ·
métadonnées · propriétés typées · références vers ses dépendances · contraintes
· provenance.

Types initiaux :

`Application` · `Module` · `Component` · `Screen` · `Service` · `Function` ·
`Entity` · `Database` · `Table` · `API` · `Endpoint` · `Contract` · `Event` ·
`Workflow` · `Task` · `Policy` · `Permission` · `SecretReference` · `Plugin` ·
`ExternalSystem` · `Runtime` · `DeploymentTarget`

## Relations

`CONTAINS` · `DEPENDS_ON` · `IMPLEMENTS` · `EXPOSES` · `CONSUMES` · `PRODUCES` ·
`CALLS` · `PUBLISHES` · `SUBSCRIBES` · `AUTHORIZES` · `PERSISTS_TO` · `RENDERS` ·
`DEPLOYS_TO`

Les relations ne sont pas interchangeables : leur typage permet l'analyse
statique et la détection de problèmes architecturaux.

## Exemple déclaratif

Voir [`schemas/uag/examples/agri-platform.yaml`](../../../schemas/uag/examples/agri-platform.yaml). Ce format est
une représentation lisible ; il ne constitue pas encore le format interne
définitif du compilateur.

## Trois représentations

| Représentation | Fonction |
|---|---|
| Source Graph | Structure déclarée par le développeur. |
| Semantic Graph | Structure vérifiée et enrichie par le compilateur. |
| Execution Graph | Dépendances et opérations nécessaires à l'exécution. |

Cette séparation évite de mélanger la configuration de l'application avec les
détails techniques de son exécution.

## Règles de validation

Le Graph Engine (E02) vérifie :

- l'unicité des identifiants ;
- la validité des références ;
- l'existence des dépendances ;
- les cycles interdits ;
- la compatibilité des types ;
- la cohérence des contrats ;
- les contraintes des plateformes ;
- les politiques de sécurité ;
- les capacités des moteurs requis.

Des **cycles légitimes** sont autorisés (certains workflows ou graphes de
données) lorsque leur sémantique est explicitement définie.

## Travaux de la Phase 2

- Schéma formel `torkitt.dev/v1` dans `schemas/uag/`.
- Crates `torkitt-graph`, `torkitt-graph-schema`, `torkitt-graph-validator`, `torkitt-graph-resolver`.
- Suite de conformité dans `conformance/uag/`.
