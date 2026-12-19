# tests/

Tests transverses au workspace. Les tests unitaires restent dans chaque crate.

| Dossier | Contenu |
|---|---|
| [`integration/`](integration/) | Scénarios de bout en bout (CLI, compilation, exécution). |
| [`compatibility/`](compatibility/) | Interopérabilité entre le Core et chaque langage ou plateforme. |
| [`security/`](security/) | Contrôles d'accès, isolation des plugins, validation des entrées. |
| [`performance/`](performance/) | Seuils de non-régression (les mesures complètes sont dans `benchmarks/`). |
| [`regression/`](regression/) | Un test par bogue corrigé, nommé d'après son issue. |
