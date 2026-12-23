# Matrice de traçabilité

| Sujet / affirmation du papier | Source / localisation | Statut | Vérification reproductible |
|---|---|---|---|
| DLC, oracle et idée des points d'attestation | [1], modèle et committed R-point signatures | Littérature | Lecture de l'article Dryja |
| Cycle d'un DLC, annonce, attestation, CET et remboursement | [2], Introduction, Oracle, Transactions | Spécification publiée | Référence de section et dépôt |
| Encodage et décomposition d'un résultat numérique | [2], Oracle et NumericOutcomeCompression | Spécification publiée; application au prix à concevoir | Relecture des formules; calculs dans le papier |
| CET distinctes selon les issues ou compressions | [2], NumericOutcomeCompression | Résultat spécifié; économies dépendantes du regroupement de paiements | Dérivation du nombre d'issues et intervalles |
| Messages fiables et états des canaux comme analogies de conception | [3], messages `open_channel`, `accept_channel`, `funding_created`, `funding_signed` | Référence de structure, pas protocole DLC imposé | Sections BOLT citées |
| Transactions/scripts et signatures de dépense | [4], formats de transactions et scripts | Référence Bitcoin Lightning, pas implémentation du projet | Sections BOLT citées |
| UTXO de financement, CET, remboursement et digest de signature SegWit v0 | [2], Transactions; [15], BIP 143 | Règles des transactions documentées; exécution DLC absente du dépôt | Relecture des sections citées; validation regtest à réaliser |
| Messages versionnés pair-à-pair | [5], formats de message et séquences | Exemple comparatif; cycle de vie annoncé en fin de vie au 30 avril 2027 | Documentation PeerSwap et avis public |
| Types Bitcoin et sérialisation | [6], `Transaction`, `Amount`, scripts et encodage | API de bibliothèque; absence dans Cargo.toml actuel | Dépendances du dépôt |
| Signatures ECDSA adaptatrices | [7], API et bindings `EcdsaAdaptorSignature` | Candidat de bibliothèque, non choisi ni exécuté ici | Version rust-secp256k1-zkp 0.11.2 |
| Origine/accès aux données du marché | [8] et [9], API ENTSO-E et page Ember | Ember est une extraction dérivée sous CC BY 4.0 | Script télécharge l'archive et imprime SHA-256 |
| 96 432 heures 2015–2025; 1 220 négatives; extrêmes, médiane et quantiles | Archive Ember, calcul du script fourni | Résultats calculés pour l'étude | `python research/analyze_prices.py --input <zip>` |
| 15 min à partir du 1er octobre 2025 | [10], annonce officielle SDAC | Fait de marché établi | Date de livraison publiée |
| +4 000 / −600 €/MWh | [10], [11], limite SDAC au 23-12-2026 | État courant, distinct de la série 2015–25 | Source SDAC et avis de changement |
| Fonctions de paiement, exposition FX, oracle, frais et transport | [12], Q1–Q8; [2] | Options et questions ouvertes | Aucun choix protocolal figé |
| Architecture logicielle et travail restant | Dépôt `src/`, `Cargo.toml`, `tests/`, CI | État observable du dépôt | Comparaison avec les fichiers versionnés |

Les numéros du tableau correspondent aux références numériques du PDF. Les résultats calculés sont des calculs de cette étude, pas des résultats rapportés par Ember. Le hash de l'archive est imprimé par le script parce que la source est mise à jour.
