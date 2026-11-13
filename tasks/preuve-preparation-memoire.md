# Préparation des gros fichiers — preuve du lot 5 (26/10/2026)

Auteur : Mathieu VIGNAUD / 2M Numérique.

Branche active : `codex/rip-preparation-memoire`, worktree autorisé `~/.codex/worktrees/pdf-analyse-unique/eko-rip`. Base : `1173ca1`, reprise du commit validé du lot 4 `cc9f376`. L'ébauche trouvée dans l'ancien worktree a été copiée puis relue et complétée ; l'ancien checkout n'a pas été modifié. Aucun merge vers main, push, tag, changement de version, release ou déploiement.

## Changement

- Une seule préparation lourde d'import ou de réédition à la fois, avec son propre sémaphore : le rendu conserve son sémaphore indépendant.
- La garde est partagée avec chaque opération bloquante. Annuler la requête ne libère pas sa place tant que le thread travaille encore. Lectures, écritures et copies PDF passent par cette garde.
- Le PDF lu puis éventuellement normalisé est partagé via `Arc<Vec<u8>>` pour la surface, le précontrôle et la construction initiale. Les clones d'Arc ne dupliquent pas le contenu.
- Une réédition repart toujours de l'original sur disque. Le produit fourni est abandonné avant de lire cet original.
- La rotation neutre emprunte le tampon au lieu de le cloner. Les anciennes sources sont libérées explicitement après édition et mosaïque. Les écritures du tampon partagé utilisent une tranche en écriture bloquante, sans copie complète supplémentaire.

Vérification de la bibliothèque installée : Tokio 1.54.1 sait déjà déplacer un Vec passé à `fs::write` via `util::as_ref::upgrade`. Le lot ne prétend donc pas corriger une copie systématique de l'ancienne API. Son écriture dédiée évite de réintroduire une copie en fournissant une référence au nouveau tampon partagé.

## Mesure A/B

Même gabarit PDF synthétique, taille **33 555 076 octets** (32 Mio de données de flux), import sans transformation, contrôle d'espace activé et rendu volontairement bloqué pour isoler la préparation. Les deux versions sont compilées avant la mesure ; `/usr/bin/time -l` s'applique directement au binaire de test, pas à Cargo ou au compilateur. Trois processus neufs par version, profil de test non optimisé sur Mac.

| Mesure | Lot 4, avant | Lot 5, après |
| --- | ---: | ---: |
| Lectures intégrales de la source par import | 4 | 1 |
| Pic RSS, passage 1 | 118 718 464 octets | 85 196 800 octets |
| Pic RSS, passage 2 | 118 669 312 octets | 84 934 656 octets |
| Pic RSS, passage 3 | 118 669 312 octets | 85 032 960 octets |
| Médiane RSS | **113,17 Mio** | **81,09 Mio** |

Sur ce scénario : environ 32 Mio de pic en moins et 96 Mio de lectures logiques intégrales évitées. Les compteurs de lecture étaient temporaires et ont été retirés. Le RSS comprend tout le processus de test, y compris la création du fichier synthétique ; ce n'est pas une mesure du seul tas Rust. Le fichier contient un gros flux non utilisé par le rendu. Ces nombres ne prédisent ni le pic d'un PDF réel arbitraire ni celui de l'impression complète.

## Vérifications

- Six tests ciblés : attente des imports, attente des rééditions (erreur de sémaphore fermé, et non simple Pending d'IO), garde après annulation, reprise après panique/erreur de lecture, tampon fourni et priorité de l'original, normalisation avant édition.
- Le test repris utilisait `echelle: 2.0` pour désigner un doublement ; cette valeur représente 2 %, pas 200 %. La fixture a été corrigée en vérifiant l'unité de l'API et conserve une attente géométrique indépendante.
- Cinq mutations contrôlées, toutes détectées : sémaphore privé pour l'import ; sémaphore privé pour la réédition ; garde non transportée dans le thread ; priorité de l'original retirée ; réutilisation des octets normalisés retirée.
- Les scripts vérifient les motifs et remplacements puis restaurent le source en `finally`, avec contrôle de son contenu. Aucun compteur ou benchmark temporaire n'est livré.
- Suite serveur complète : **259 tests réussis, zéro échec, deux ignorés**, en 28,74 s. Les ignorés restent le benchmark géométrique manuel et la capture Epson externe.
- Clippy serveur sur toutes les cibles, `-D warnings` : conforme. `git diff --check` conforme.
- Relecture indépendante du vrai diff : favorable. La remarque sur les copies disque après annulation a été traitée en transportant aussi leur garde.

## Limites et suite

Le sémaphore borne la concurrence des préparations d'import/réédition, **pas un nombre d'octets de RAM**. Un seul fichier volumineux, ses transformations et les parseurs peuvent encore consommer beaucoup de mémoire. Le rendu peut fonctionner en parallèle ; certaines compositions et certains aperçus lisent encore leurs sources hors de ce sémaphore. Aucun essai de fichier de 8 Go ni de machine d'atelier effectué.

Les erreurs silencieuses du précontrôle restent volontairement au **point 6**. Aucun fichier d'interface ni pilote modifié. Pas de construction client ou de paquet de livraison pour ce lot non fusionné.

Logs : `/private/tmp/eko-rip-lot5-{tests-final-cibles,mutation-import,mutation-reedition,mutation-annulation,mutation-original,mutation-normalisation,suite-complete,clippy}.log`. Mesures détaillées : `/private/tmp/eko-rip-memoire-resultats.json` et `eko-rip-memoire-{base,corrige}-{0,1,2}.log`. Scripts temporaires : `/private/tmp/eko-rip-mesure-memoire.py` et `/private/tmp/eko-rip-lot5-mutations.py`.
