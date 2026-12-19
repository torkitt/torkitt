# Sécurité et permissions

La sécurité n'est pas un module ajouté à la fin : elle traverse le Core, le
Compiler, les Contracts, les Plugins et le Runtime.

## Security Engine (E09)

RBAC · ABAC · permissions granulaires · OAuth 2.0 et OpenID Connect · MFA ·
gestion des secrets · chiffrement · audit · isolation des plugins · validation
des entrées · gestion des certificats · sécurité des communications.

## Compile-time vs runtime

| Compile-time | Runtime |
|---|---|
| Vérification des types | Authentification |
| Détection des configurations incohérentes | Autorisation |
| Analyse des contrats | Contrôle des accès |
| Détection de permissions manquantes | Isolation des processus |
| Vérification des dépendances | Validation des requêtes |
| | Rotation des secrets |
| | Journalisation des opérations |

> La vérification à la compilation ne remplace **jamais** le contrôle d'accès à
> l'exécution.

## Règles pour le dépôt

- `unsafe_code = "forbid"` au niveau workspace ; exceptions limitées aux crates FFI, justifiées et revues.
- Les secrets ne sont jamais stockés dans l'UAG : seul le type de nœud `SecretReference` y figure.
- Audit des dépendances (`cargo-deny`) à chaque pull request.
- Signalement des vulnérabilités : voir [SECURITY.md](../../../SECURITY.md).
