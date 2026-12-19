# Politique de sécurité

## Versions prises en charge

TORKITT est en Phase 0 : aucune version n'est encore publiée. Dès la première
publication, ce tableau indiquera les versions qui reçoivent des correctifs.

| Version | Supportée |
|---|---|
| `main` | ✅ (meilleur effort) |

## Signaler une vulnérabilité

**N'ouvrez pas d'issue publique pour une vulnérabilité.**

Utilisez la fonction GitHub
[« Report a vulnerability »](https://github.com/torkitt/torkitt/security/advisories/new).
Indiquez si possible : la description, les étapes de reproduction, l'impact
estimé et une proposition de correctif.

Engagements des mainteneurs :

- accusé de réception sous 72 heures ;
- première évaluation sous 7 jours ;
- divulgation coordonnée une fois le correctif disponible.

## Principes

La sécurité traverse le Core, le Compiler, les Contracts, les Plugins et le
Runtime (voir [docs/architecture/SECURITY.md](docs/explanation/architecture/SECURITY.md)).
La vérification à la compilation ne remplace jamais le contrôle d'accès à
l'exécution.
