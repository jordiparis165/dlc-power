# Papier de recherche

Le texte principal et sa bibliographie sont dans `paper.tex`; `paper.pdf` est la version compilée. Les citations sont numériques, avec les entrées complètes dans le fichier LaTeX. `traceability.md` relie les affirmations aux sources et précise si elles relèvent de la littérature, d'un calcul, du dépôt existant ou d'une décision de conception encore ouverte.

## Reproduire les chiffres et les figures

Prérequis : Python 3.12+ et matplotlib.

```sh
python -m pip install matplotlib
python research/analyze_prices.py
```

Le script télécharge l'archive horaire Ember et génère `results/annual_summary.csv`, `results/source_manifest.txt` et `figures/france_prices.pdf`/`.png`. Pour analyser un snapshot archivé localement :

```sh
python research/analyze_prices.py --input chemin/vers/european_wholesale_electricity_price_data_hourly.zip
```

L'archive brute n'est pas incluse. Ember indique la licence CC BY 4.0 et sa méthode de préparation, dont l'interpolation possible des observations horaires manquantes : [page et données Ember](https://ember-energy.org/data/european-wholesale-electricity-price-data/). Le manifeste de résultats enregistre l'URL et le SHA-256 du snapshot utilisé.

## Comprendre le règlement Bitcoin

Le papier distingue ce que Bitcoin valide sur chaîne (UTXO, script, signature, délais et transaction de dépense) du calcul DLC effectué par les participants hors chaîne (prix, oracle, payoff et sélection de la CET). La transaction de financement verrouille les fonds; la CET correspondant à l'attestation ou le remboursement temporisé dépense ensuite cet UTXO. Le dépôt ne contient pas encore ce protocole exécuté : la section dédiée du papier décrit le modèle spécifié et les validations regtest à réaliser.

## Compiler

Avec Tectonic :

```sh
cd research
tectonic -X compile paper.tex
```

La CI compile le PDF et vérifie que le tableau statistique est à jour. Le manifeste peut différer par ses fins de ligne et les métadonnées des figures PDF/PNG dépendent des versions locales de Matplotlib; les figures sont donc régénérées localement avec le script, sans comparaison binaire inter-plateforme dans la CI.
