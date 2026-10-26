# Géométrie PDF — preuve du lot 4 (26/10/2026)

Auteur : Mathieu VIGNAUD / 2M Numérique.

Base RIP : `ce2459b`, version 0.26.0. Branche `codex/rip-geometries-pdf`, worktree isolé dans `eko-rip-worktrees/geometrie-pdf`. Les lots ERP 1 à 3 sont conservés dans leurs commits locaux distincts (`eefbf375`, `d9d7fc90`, `049f2f6b`). Aucun merge, push, tag, changement de version, release ou déploiement.

## Changement

`imbrication::tailles_pages` analyse le PDF et parcourt son arbre de pages une fois, puis extrait toutes les MediaBox. L'extracteur de taille est partagé avec la fonction unitaire existante. Les erreurs globales et les erreurs de chaque page restent distinctes.

Les boucles de calcul de surface, alertes Kona, rotation automatique et géométries source/produit utilisent cette analyse groupée. Le calcul de surface du contrôle d'espace est exécuté dans `spawn_blocking` ; une erreur de jointure remonte comme erreur interne.

Les comportements antérieurs sont préservés : surface et alertes s'arrêtent à la première page invalide ; la rotation refuse un document partiellement lisible ; les géométries conservent les positions des pages sources invalides ou manquantes, et s'arrêtent au premier produit invalide.

## Mesure A/B

Même PDF synthétique en mémoire : 100 pages aux dimensions différentes, 10 005 octets. Comparaison de la boucle unitaire historique avec l'analyse groupée ; égalité des résultats vérifiée avant chronométrage, échauffement, cinq passages en alternant l'ordre ancien/nouveau.

| Passage | Boucle historique | Analyse groupée |
| --- | ---: | ---: |
| 1 | 128,141 ms | 1,188 ms |
| 2 | 117,229 ms | 1,146 ms |
| 3 | 117,347 ms | 1,719 ms |
| 4 | 116,195 ms | 1,163 ms |
| 5 | 120,521 ms | 1,225 ms |

Médianes : 117,347 ms et 1,188 ms, soit environ 99 fois moins de temps sur cette extraction. La mesure initiale séparée de la boucle historique donnait une médiane de 119,869 ms.

Mesure locale Mac en profil de test non optimisé, sans disque ni Ghostscript. Ce n'est pas une mesure du temps complet d'import, de rendu ou d'impression ; ce facteur ne doit pas être annoncé comme un gain global du RIP.

Reproduction : `cargo test -p eko-rip-serveur --locked --offline mesure_geometrie_pdf -- --ignored --nocapture`. Le benchmark est volontairement ignoré dans la suite courante et n'impose aucun seuil de temps.

## Vérifications

- Suite serveur complète : **253 réussites, zéro échec, deux tests ignorés**, en 26,59 s. Les ignorés sont le benchmark manuel et le test préexistant de capture ESC/P2 externe.
- `cargo clippy -p eko-rip-serveur --all-targets --locked --offline -- -D warnings` : conforme.
- Géométries testées : MediaBox décalées et coordonnées négatives, erreurs intermédiaires, PDF illisible ou vide, surface en m², index des alertes Kona, rotation seulement si toutes les pages tiennent, source invalide ou plus courte et absence d'original.
- Instrumentation temporaire vérifiée : **101 analyses contre une** pour les mêmes 100 pages ; instrumentation retirée après la preuve.
- Assertion temporaire exécutée dans le test du seuil d'espace : le calcul tourne sur un thread différent du thread Tokio appelant ; assertion retirée après la preuve.
- Contre-épreuves : rétablir un parsing par page fait échouer la preuve de comptage ; sauter les pages invalides au lieu de s'arrêter fait échouer deux tests ; ignorer l'origine MediaBox fait échouer le test des dimensions.
- Scripts de preuve : motifs et remplacements contrôlés, restauration dans `finally`, identité des sources corrigées vérifiée. Aucun compteur ou assertion temporaire livré.
- Relecture indépendante du diff et des politiques d'erreur : favorable. `git diff --check` conforme.

## Limites et suite

L'analyse groupée ajoute un tableau de tailles et d'erreurs proportionnel au nombre de pages ; le document analysé est libéré au retour. Les lectures intégrales distinctes du fichier, les copies de données et la concurrence de préparation restent le **point 5**. Normalisation, précontrôle et rendu peuvent toujours analyser le même fichier séparément. La gestion du contrôle préalable impossible reste le point 6.

Aucun fichier d'interface ni pilote de machine modifié. Aucun tirage physique ou essai d'atelier effectué. Les tests réseau de la suite utilisent des simulations locales.

Logs : `/private/tmp/eko-rip-{mesure-initiale,mesure-ab,preuve-analyses,preuve-thread,mutation-reparsing,mutation-prefixe,mutation-boites,suite-complete,clippy}.log` ; script temporaire : `/private/tmp/eko-rip-preuves.py`.
