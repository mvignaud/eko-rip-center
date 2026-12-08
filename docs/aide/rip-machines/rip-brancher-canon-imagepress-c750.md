---
titre: Brancher la presse Canon imagePRESS C750
description: Branchez la Canon imagePRESS C750 en IPP pour que le RIP lui envoie des PDF imposés, avec magasin papier et finitions.
sous_rubrique: rip-machines
position: 8
mots_cles: canon, imagepress, c750, presse numérique, ipp, imposition, livret, finition, magasin papier
---

La Canon imagePRESS C750 est une presse numérique feuille à feuille. Le RIP prépare le travail (imposition, composition, données variables) et lui envoie un PDF terminé par IPP.

## Avant de commencer

Il vous faut un compte administrateur et la presse allumée, au repos, branchée au réseau du serveur avec une adresse fixe.

## Étapes

1. Réservez une adresse fixe pour la presse sur votre routeur.
2. Dans le client, ouvrez **Administration…**, vue **Système**, section **Machines**, et cliquez **Ajouter une machine**.
3. Choisissez le modèle **Canon imagePRESS C750 (presse feuille à feuille)**.
4. Dans **Connexion**, choisissez **IPP**, saisissez l'adresse de la presse, le port 631 et le chemin de la file, puis cliquez **Enregistrer**.
5. Sondez la presse : le RIP liste ses formats, ses magasins papier, ses supports, ses finitions et ses consommables.
6. Préparez le travail, relisez le PDF composé, contrôlez les consignes puis envoyez.

## Bon à savoir

- Le RIP n'envoie que ce que la presse annonce : un magasin, un format ou une finition absents de la sonde sont refusés avant l'envoi.
- Un papier différent pour une plage de pages (couverture, annexes) n'est possible qu'avec une presse qui l'annonce, et sans imposition.
- Cette presse est en cours d'intégration : signalez tout écart avec **Signaler un problème…**.
- « La presse ne répond pas » : vérifiez l'adresse, le port 631 et le chemin de la file.

## Voir aussi

- [Ajouter une machine au RIP](rip-ajouter-une-machine.md)
- [Choisir la connexion d'une machine](rip-choisir-la-connexion-d-une-machine.md)
- [Connaître les machines prises en charge](rip-connaitre-les-machines-prises-en-charge.md)
