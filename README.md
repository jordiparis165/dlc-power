# DLC Power

Base de travail du projet ESILV 2026 sur les contrats à terme d'électricité réglés par Discreet Log Contracts sur Bitcoin.

Le dépôt contient actuellement un outil Rust pour explorer une fonction de paiement plafonnée, une énumération d'intervalles de paiement égaux, des tests de base et une CI. Il ne contient pas encore de DLC exécutable, de portefeuille Bitcoin, de signatures adaptatrices ni de transactions diffusables.

La fiche du cours impose que le groupe conçoive et rédige lui-même la spécification du protocole. Aucune option des questions Q1–Q8 n'est présélectionnée ici. Les PDF fournis au démarrage restent dans le dossier local et ne sont pas publiés dans ce dépôt public.

## Démarrage

Prérequis : Rust stable et Cargo.

```sh
cargo run -- explore -10 10 1000 500 25 1 0
```

La commande prend le prix minimum, maximum, collatéral total en satoshis, paiement initial de A en satoshis, numérateur de pente, dénominateur de pente et prix d'exercice. Les valeurs de prix sont des entiers dans une unité commune choisie pour l'expérience. La sortie CSV regroupe des prix consécutifs qui donnent le même paiement. La formule est `A = clamp(base + pente_num * (prix - strike) / pente_den, 0, collatéral)` et `B = collatéral - A`. La division entière s'arrondit vers zéro. Aucun frais n'est déduit et l'énumération est limitée à un million d'issues.

Ces intervalles ne sont pas des CET et ne prouvent pas qu'une et une seule transaction serait dépensable pour chaque attestation d'oracle.

## État et contribution

Voir [l'état des livrables](docs/STATUS.md), [les décisions de conception à traiter](docs/questions.md) et [les consignes de contribution](CONTRIBUTING.md). Les contrôles locaux exécutés par la CI sont `cargo fmt`, `cargo clippy` et `cargo test`.

La note sur l'assistance IA est dans [docs/ia.md](docs/ia.md).
