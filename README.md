# DLC Power — base exploratoire

Projet de cours : étude d'un contrat sur le prix day-ahead de l'électricité, réglé en bitcoin par DLC. Cette version est un outil de calcul exploratoire, **pas un portefeuille, pas un DLC et pas une implémentation utilisable avec de vrais fonds**.

La fiche du cours impose que le design et la spécification soient l'œuvre du groupe. Les décisions Q1–Q8 de la proposition restent donc à prendre et à rédiger par ses membres. Les paramètres et conventions ci-dessous ne sont que ceux de cet outil, et ne constituent pas une proposition de protocole.

## Exécuter

Installer Rust et Cargo, puis :

```sh
cargo test
cargo run -- explore -10 10 1000 500 25 1 0
```

Les arguments sont : minimum, maximum, collatéral total en satoshis, paiement initial à A en satoshis, numérateur et dénominateur de pente, prix d'exercice. Les prix sont des entiers dans une unité commune choisie par l'utilisateur. La sortie CSV regroupe les prix consécutifs de même paiement. La formule calcule `A = clamp(base + pente_num * (prix - strike) / pente_den, 0, collatéral)` et `B = collatéral - A`. La division entière s'arrondit vers zéro. Aucun frais n'est déduit. L'étendue est limitée à un million d'issues.

Le nombre d'intervalles n'est pas le nombre de CET : aucune décomposition par préfixes, signature adaptatrice ni transaction n'est implémentée. Cet outil ne démontre ni l'unicité d'une CET exécutable ni la sécurité d'un DLC.

## État et prochaines étapes

- Présent : calcul de paiement paramétrable, énumération d'intervalles, tests de bornes et de conservation.
- À faire par le groupe : fixer et justifier Q1–Q8, rédiger la spécification BOLT et définir les vecteurs de test attendus.
- À implémenter après ces décisions : protocole et validation des messages, oracle, signatures adaptatrices à l'aide d'une bibliothèque adaptée, financement, CET, remboursement, CLI de portefeuille, intégration Bitcoin Core regtest et mesures de coût.
- À vérifier : propriété d'unicité de CET, frais et poussière, remboursement à échéance, scénarios adversariaux et reprise après interruption.

Voir [les questions ouvertes](docs/questions.md) et [la note sur l'assistance IA](docs/ia.md). Les documents PDF d'origine restent dans le dossier local ; ils ne sont pas inclus dans le dépôt.
