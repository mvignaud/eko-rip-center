# Fiery G100

## Ce que fait le RIP

La presse Fiery G100 est une presse numérique feuille à feuille, pilotée par son serveur d'impression. Le RIP prépare le
travail lui-même et envoie à la presse un PDF terminé, par IPP : imposition (grille, livret
piqué avec retrait du dos, cahiers, couper et empiler), composition (chapitres qui
commencent à droite, pages blanches, intercalaires à onglet, papiers mixtes, numérotation),
données variables (publipostage par plage ou par échantillon), puis les consignes de
l'opérateur : recto verso, magasin papier, support, finitions, bac de sortie.

Le RIP ne devine aucun nom de magasin ni de finition : il interroge la presse (**sonde**) et
n'envoie que ce qu'elle annonce. Une consigne absente de la liste est refusée avant l'envoi.

> [!NOTE]
> Cette machine est en cours d'intégration : l'envoi n'a pas encore été essayé sur la presse
> réelle. Signaler tout écart avec **Signaler un problème…** dans le client.

## Brancher

Réseau, IP fixe, connexion **IPP** : l'adresse de la presse, le port 631 et le chemin de la
file (par exemple `/ipp/print`). Le chemin exact est celui que la presse annonce.

## Sur la machine

La presse doit être allumée, au repos, et accepter les travaux PDF par le réseau. Les
magasins papier (magasin d'alimentation supplémentaire compris) et le module de finition
sont lus par la sonde : rien à saisir à la main.

## Dans le RIP

1. Ajouter la machine : modèle **Fiery G100**, connexion **IPP**.
2. Sonder la presse (`GET /api/machines/<id>/sonde`) : le RIP liste ses formats, ses
   magasins, ses supports, ses finitions et ses consommables.
3. Préparer le travail (`POST /api/presses/apercu`) : le PDF composé et imposé s'ouvre pour
   relecture, avec les plages de pages qui changent de papier.
4. Garder les réglages d'un travail type sous un nom (`PUT /api/presses/modeles/<nom>` : feuille, composition, imposition, consignes) puis les reprendre avec `"modele": "<nom>"` ; la demande peut en remplacer un réglage.
4b. Contrôler le PDF avant de le préparer (`POST /api/presses/controle` : `travail`, `feuille`, `livret` facultatifs) : PDF chiffré ou vide, pages sans taille ou de formats différents, fond perdu absent. Le RIP répond `constats` et `bloquant`.
5. Contrôler les consignes (`POST /api/machines/<id>/presse/verifier`), puis envoyer
   (`POST /api/machines/<id>/presse/envoyer`).
6. Suivre les envois (`GET /api/presses/journal`, filtre `?machine=<id>`) : les 200 derniers, avec l'heure, le travail, le nombre de pages et l'issue (`envoye`, `refuse` si la presse n'a pas les options demandées, `echec` si elle est injoignable).

## Vérifier

`nc -vz <ip> 631` depuis le serveur, puis la sonde : une réponse lisible prouve que la
presse parle IPP et accepte le PDF directement.

## Ennuis courants

- **« La presse ne répond pas ou refuse la sonde »** : adresse, port 631 ou chemin de la file
  incorrects, ou presse éteinte.
- **« La presse n'annonce pas ce qui est demandé »** : un magasin, un format, une finition ou
  un recto verso absents de la liste de la sonde ; choisir parmi ceux qu'elle annonce.
- **Papier différent par plage de pages refusé** : la presse n'annonce pas la prise en charge
  des surcharges de page ; préparer deux travaux, ou retirer l'imposition.
