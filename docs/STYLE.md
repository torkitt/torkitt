# Guide de style de la documentation

## Structure (Diátaxis)

| Type | Dossier | Question du lecteur | Règle d'écriture |
|---|---|---|---|
| Tutoriel | `tutorials/` | « Apprends-moi » | Un parcours guidé qui réussit à coup sûr. Pas d'alternatives ni de théorie. |
| Guide pratique | `how-to/` | « Comment faire X ? » | Une tâche, des étapes numérotées, un résultat vérifiable. Suppose les bases connues. |
| Référence | `reference/` | « Qu'est-ce que c'est exactement ? » | Description neutre, complète et structurée comme le code ou le schéma décrit. |
| Explication | `explanation/` | « Pourquoi ? » | Contexte, choix, alternatives, conséquences. Pas d'instructions. |

Les ADR (`adr/`) et la roadmap (`roadmap/`) sont des documents de décision et de
planification, rangés à part.

## Forme d'une page

1. Un seul titre `#` en tête, à la casse d'une phrase.
2. Une phrase d'introduction qui dit ce que la page apporte.
3. Pour les tutoriels et guides : une section **Prérequis**, des étapes numérotées et une section **Vérifier**.
4. Des liens relatifs vers les autres pages, jamais d'URL absolue vers ce dépôt.
5. Les blocs de code portent un langage (`console`, `yaml`, `rust`, `toml`, `text`).

## Langue et typographie

- Documentation en français ; termes techniques anglais conservés quand ils sont d'usage (runtime, workspace, backend).
- Pas de tiret cadratin : utiliser les deux-points, la virgule ou des parenthèses.
- Une espace avant `:` ; pas d'espace avant `.` ou `,`.
- Les noms de commandes, fichiers, crates et types sont entre accents graves : `torkitt check`, `Cargo.toml`, `torkitt-core`.
- Les fonctionnalités non encore implémentées sont signalées comme telles (« prévu en Phase 1 »).

## Vérification

La CI vérifie que tous les liens relatifs des fichiers Markdown pointent vers un
fichier existant (`tools/scripts/check_links.py`).
