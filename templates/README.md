# templates/

Modèles de projets utilisés par `torkitt new --template <nom>` (Phase 1).

| Dossier | Modèle | Phase |
|---|---|---|
| [`backend/`](backend/) | API HTTP avec contrat UAC et base de données | 4 |
| [`web/`](web/) | Application Web (adaptateur Web) | 6 |
| [`desktop/`](desktop/) | Application Desktop | 6 |
| [`mobile/`](mobile/) | Application Android / iOS | 6 |
| [`distributed/`](distributed/) | Services répartis sur plusieurs processus ou machines | 7 |

Chaque modèle contient un `torkitt.yaml` valide selon `schemas/uag/` et doit
passer `torkitt check` sans modification.
