# Contribuer

## Prérequis

- Rust stable et Cargo.
- Git.
- Bitcoin Core en mode regtest sera nécessaire lorsque les tests d'intégration on-chain seront ajoutés.

## Vérifications locales

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --all-features
```

La CI exécute ces mêmes contrôles pour chaque pull request vers `main` et chaque mise à jour de `main`.

## Changements du protocole

Ne pas traiter les paramètres de l'outil exploratoire comme des décisions de protocole. Toute décision concernant le sous-jacent, les paiements, l'oracle, les scripts Bitcoin, les transactions ou les messages doit être discutée et justifiée par le groupe, puis reflétée dans une spécification écrite par le groupe avant d'être codée.
