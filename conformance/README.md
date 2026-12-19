# conformance/

Suites de conformité : elles définissent ce qu'une implémentation **doit**
accepter ou rejeter. Toute implémentation (Rust, ou un outil tiers) qui prétend
lire les formats TORKITT doit passer ces cas.

| Dossier | Contenu | Statut |
|---|---|---|
| `uag/valid`, `uag/invalid` | Applications et graphes UAG | Actif (validation de schéma) |
| `uac/valid`, `uac/invalid` | Contrats UAC | Actif (validation de schéma) |
| `compiler/` | Entrées et sorties attendues du compilateur (TIR, diagnostics) | Phase 3 |
| `runtime/` | Comportements attendus du runtime | Phase 3 |

Chaque cas `invalid/` commence par un commentaire `# reason:` qui explique la
règle violée. Exécution : `python3 tools/scripts/validate_schemas.py`.
