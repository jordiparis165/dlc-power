# Statut du projet

| Livrable | État |
| --- | --- |
| Calcul de paiement exploratoire et regroupement des issues égales | Implémenté, sans frais ni preuve DLC |
| Tests unitaires et par propriétés déterministes | Première base présente |
| Contrat des messages et spécification de protocole | À concevoir et rédiger par le groupe |
| Oracle et annonces | À implémenter après les décisions de conception |
| Signatures adaptatrices | À implémenter avec une bibliothèque adaptée et documentée |
| Funding, CET, refund, transactions brutes | À implémenter |
| Bitcoin Core regtest | À mettre en place |
| Fuzzing et mesures de coût | À ajouter |
| Présentation et rapport de résultats | À préparer par le groupe |

## Ordre suggéré

1. Le groupe documente ses décisions pour Q1–Q8 dans `docs/questions.md`.
2. Le groupe rédige et relit la spécification pair-à-pair et transactions avant d'en faire une API.
3. L'implémentation est ajoutée par couches, avec des vecteurs de test dérivés de la spécification.
4. Les tests d'intégration vérifient les dépenses en regtest et les mesures de coût sont reproductibles.

Les choix du groupe restent à consigner dans la spécification. Ce tableau décrit le travail restant, sans arrêter ces choix.
