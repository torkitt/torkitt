# Proposer un ADR

Un ADR est obligatoire quand un changement modifie une décision d'architecture,
une API publique, le modèle UAG/UAC, la TIR ou les règles d'interopérabilité
(voir [GOVERNANCE.md](../../GOVERNANCE.md)).

## Étapes

1. Prenez le numéro suivant dans le [registre](../adr/README.md).
2. Copiez le modèle :

   ```console
   $ cp docs/adr/TEMPLATE.md docs/adr/0017-titre-court.md
   ```

3. Remplissez chaque section : Status (`Proposed`), Context, Decision, Alternatives, Consequences, Security Impact, Performance Impact, Migration Strategy.
4. Ajoutez la ligne de l'ADR au tableau du [registre](../adr/README.md).
5. Si l'ADR remplace une décision existante, passez l'ancienne au statut `Superseded` avec un lien vers le nouvel ADR.
6. Poussez sur une branche dédiée et demandez une revue.

## Vérifier

- Le fichier suit le nom `NNNN-titre-court.md`.
- Le registre contient la nouvelle ligne.
- Le statut passe à `Accepted` ou `Rejected` seulement après la revue.
