# Fiabilisation ERP / RIP - lot 4, 26/10/2026

Base RIP : ce2459b (0.26.0). Branche codex/rip-geometries-pdf.
Lots ERP 1 a 3 valides separement, aucun merge/deploiement dans cette session.

- [x] Lire consignes Claude, plan et lecons RIP communs ; examiner appels via Graphify et code.
- [x] Mesurer la boucle actuelle sur un PDF multipage reproductible, a resultat identique.
- [x] Extraire les tailles de toutes les pages avec une seule analyse du document ; preserver les erreurs par page.
- [x] Remplacer les boucles de geometrie et deplacer le calcul de surface dans spawn_blocking.
- [x] Tester geometries, arret sur page invalide, alertes Kona et rotation ; contre-epreuves et A/B.
- [x] Cargo test serveur, clippy, relecture independante et preuve ecrite.
- [x] Point 4 valide ; reprise du point 5 autorisee. Aucun merge ou deploiement.

## Lot 5 - Preparation bornee et reutilisation du PDF

Base 1173ca1 (copie du lot 4 valide cc9f376), branche codex/rip-preparation-memoire.
Reprise de l’ebauche existante ; son checkout d’origine est preserve.
- [x] Examiner allocations, captures de buffers, callers et annulation des closures bloquantes.
- [x] Ajouter une seule preparation lourde a la fois, independante du rendu ; conserver la garde dans les operations bloquantes apres annulation.
- [x] Reutiliser le buffer PDF normalise pour surface, precontrole et construction initiale ; garder l'original prioritaire en reedition.
- [x] Conserver les ecritures sans copie complete du tampon partage et retirer la copie de rotation.
- [x] Tester attente avant traitement, erreurs liberant le permis, annulation, normalisation et original prioritaire.
- [x] Mesurer lectures/copies/concurrence, contre-epreuves, suite serveur complete, clippy, revue et preuve.
- [x] Point 5 valide ; point 6 autorise par l’utilisateur.

Preuve lot 5 : tasks/preuve-preparation-memoire.md ; suite serveur 259 reussites, 2 ignores ; cinq mutations detectees et revue conforme.

## Lot 6 - Precontrole explicite

Base : point 5 valide, commit 4362bc2 ; branche codex/rip-precontrole-explicite.
- [x] Examiner chargement PDF, tache bloquante et erreurs partielles de contenu.
- [x] Ajouter alertes non bloquantes pour impossibilite globale et pages incompletes, en conservant les alertes connues.
- [x] Recuperer explicitement les erreurs de tache, journaliser avec le travail et conserver dans job.json.
- [x] Traduire FR/EN et documenter ; verifier syntaxe, doublons et affichage local.
- [x] Tests, contre-epreuves, suite serveur complete, clippy et relecture independante.
- [x] Preuve ecrite ; aucune fusion, release ou intervention atelier.
