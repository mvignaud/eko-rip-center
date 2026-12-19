# Changelog

Toutes les évolutions notables d'E-KO RIP Center. Format inspiré de
[Keep a Changelog](https://keepachangelog.com/fr/1.1.0/), versions en
[SemVer](https://semver.org/lang/fr/).
*All notable changes. English summary under each version.*

**Numérotation (décision du 25/10/2026)** : `X.Y.Z` — **X** version majeure, chacune avec un
nom tiré de l'imprimerie (Gutenberg, Garamond, Cyan, Magenta, Dorure…) ; **Y** fonction,
pilote ou correctif ordinaire ; **Z** correctif de sécurité seulement. La **1.0.0**, première
version nommée, sortira quand le RIP couvrira 100 % des fonctions de la feuille de route de
parité ; d'ici là, 0.Y.Z.
*Versioning: X major (named after printing), Y features/drivers/fixes, Z security fixes only;
1.0.0 when feature parity is reached.*

## [Non publié]

### Ajouté
- **Socle des presses feuille à feuille** (préparation du support d'une presse numérique à
  magasin papier et module de finition ; rien n'est encore visible dans les écrans). Trois
  modules du serveur, testés sans machine : `feuille` (imposition en grille centrée avec fond
  perdu et traits de coupe, livret piqué avec retrait du dos, cahiers de dos carré, couper et
  empiler, publipostage par plage ou échantillon), `composition` (chapitres côté droit, pages
  blanches, intercalaires à onglet, papiers mixtes, numérotation) et `presse` (consignes IPP :
  recto verso, magasin, support, finitions, papiers par plage de pages ; sonde de la machine
  qui liste ce qu'elle accepte, sans rien imprimer).
- **Canon imagePRESS C750 au catalogue** (connexion IPP) et routes de presse : sonde de la machine
  (`GET /api/machines/{id}/sonde`), contrôle des consignes (`POST …/presse/verifier`), aperçu du PDF
  composé et imposé (`POST /api/presses/apercu`) et envoi (`POST …/presse/envoyer`), refusé avant
  l'envoi si la presse n'annonce pas le magasin, le format ou la finition demandés. Page machine,
  article d'aide et feuille de route mis à jour ; envoi pas encore essayé sur la presse réelle.
- **Fiery G100 au catalogue** (connexion IPP) : même pilotage que la Canon imagePRESS C750 (sonde, contrôle des consignes, aperçu composé et imposé, envoi, journal). Page machine FR/EN, article d'aide FR/EN, clients Mac, Linux, Windows et mobile à jour ; envoi pas encore essayé sur la presse réelle.
- **Modèles de travail de presse** (`GET /api/presses/modeles`, `PUT` et `DELETE …/{nom}`, réservés à l'administrateur) : feuille, composition, imposition et consignes réglées une fois, reprises par `"modele": "nom"` à l'aperçu et à l'envoi ; la demande remplace un réglage du modèle.
- **Journal des envois de presse** (`GET /api/presses/journal`) : chaque envoi à la presse est noté (heure, travail, pages, issue envoyé, refusé ou échec), les 200 derniers.
- **Contrôle du PDF avant imposition** (`POST /api/presses/controle`) : PDF chiffré ou vide, pages sans taille, formats mélangés, fond perdu manquant ; réponse `constats` et `bloquant`.
*Fiery G100 added (IPP, same as the Canon). Canon imagePRESS C750 added (IPP), with probe, option check, composed/imposed preview and send routes; real-press test pending. Groundwork modules: imposition, composition, IPP job tickets.*

## [0.35.0] — 2026-11-12

### Corrigé
- **Statuts machine affichés en français dans l'app mobile.** Les états renvoyés par les
  imprimantes (`prtAlertDescription`, SNMP) sont traduits côté serveur : ajout de `ready`
  (« prête »), `panel setting` (« réglages sur le panneau ») et d'états transitoires courants
  (vérification des buses, chargement de l'encre, mise à jour, annulation, préparation…),
  affichés en français sur l'écran Machines au lieu de l'anglais brut. Ces états transitoires
  ne déclenchent plus de notification. *Machine statuses now shown in French in the mobile app
  (added `ready`, `panel setting` and common transient states); transient states no longer notify.*

## [0.34.0] — 2026-11-08

### Ajouté
- **Suivi des plantages (Sentry) pour le serveur RIP et la plate-forme Cloud.** Désactivé tant
  que `SENTRY_DSN` n'est pas renseigné (`/etc/default/eko-rip-serveur`, `secrets.env` du Cloud) ;
  coupé aussi par `EKO_TELEMETRIE=0` sur le serveur. Aucune donnée personnelle (adresse IP,
  en-têtes) sauf `SENTRY_PII=1`. *Crash reporting for the RIP server and the Cloud platform, off
  unless `SENTRY_DSN` is set; no personal data unless `SENTRY_PII=1`.*
- **Cloud E-KO RIP en cinq langues.** Le portail platform.e-ko.rip, ses e-mails et la bulle du
  support s'affichent en français, anglais, espagnol, italien ou allemand : langue du navigateur
  au premier passage, sélecteur FR · EN · ES · IT · DE au pied des pages, choix gardé sur le
  compte pour les e-mails. Les textes juridiques restent en français. Catalogues
  `cloud/langues/*.json`, contrôlés par `cloud/tests/langues.rs`.
  *E-KO RIP Cloud portal, e-mails and support bubble in French, English, Spanish, Italian and German.*
- **Cloud E-KO RIP : « Mes demandes ».** La page Support liste les demandes écrites du compte
  (statut, type, réponse non lue), avec « Nouvelle demande » (type, urgence, objet, 5 pièces
  jointes de 10 Mo), le fil de chaque demande, la réponse et « Marquer comme résolue ». E-mails
  à chaque réponse et à la résolution, sans le texte de la réponse. La bulle suit la langue de
  la page. *Cloud: "My requests" page (new request with attachments, thread, reply, mark as
  resolved) and e-mail notices.*
- **Cloud E-KO RIP : connexion avec un compte Suite E-KO.** Troisième fournisseur de connexion
  à côté de Google et Facebook (ERP en OpenID Connect, code d'autorisation avec PKCE S256) :
  se connecter, créer un compte ou lier un compte existant depuis « Mon compte ». Les comptes du
  Cloud restent propres au Cloud ; l'administration règle l'adresse de l'ERP, l'identifiant et le
  secret du client.
  *Cloud: sign in with an E-KO Suite account (OpenID Connect with PKCE), next to Google and Facebook.*
- **Cloud E-KO RIP : offres payantes.** Gratuit à vie (1 site, 1 imprimante, 1 découpeur), puis
  À la machine, Atelier et Pro, facturés par GOLDEN PRINT. Page « Abonnement » du portail,
  souscription avec SIREN et code promo ou partenaire, paiement par carte sur la page (3-D Secure
  intégré) ou prélèvement SEPA avec mandat signé par code SMS, factures en PDF, résiliation à
  l'échéance. 30 jours d'essai de l'offre Atelier à la première souscription payante du compte
  (une seule fois, sans facture avant la fin de l'essai). Tous les e-mails (facture, relances, retour au Gratuit, fin d'essai…) partent de la
  plate-forme. Dépassement d'offre : 14 jours de grâce puis accès à distance du site suspendu.
- **Sauvegardes en ligne de la configuration.** Le serveur RIP déclare ses machines et envoie sa
  sauvegarde chaque nuit, après chaque changement et à la demande ; conservation selon l'offre,
  alertes de quota et d'échec, restauration depuis le portail.
- **CGV** de la plate-forme, CGU et politique de confidentialité mises à jour.
- **Cloud E-KO RIP : support en direct.** Bulle du support en direct en bas à droite de toutes
  les pages connectées du portail (le lien « Support » du menu l'ouvre aussi) : le client est
  reconnu sans rien saisir (identité signée par la plate-forme, nom, e-mail, société), l'historique
  des échanges reste dans la bulle et les réponses arrivent par e-mail quand la page est fermée.
  À la déconnexion, la discussion est retirée du navigateur. Les demandes encore ouvertes de
  l'ancien support restent lisibles 30 jours sur la page « Support » (lecture seule). Widget
  activé par `CHATWOOT_WEBSITE_TOKEN` et `CHATWOOT_HMAC_TOKEN` (posés par `deploy-cloud.yml`).
  *Cloud: live support bubble on every signed-in page, with a signed identity; old open requests
  stay readable for 30 days.*

### Corrigé
- **Cloud E-KO RIP : logo des e-mails cassé.** Le logo en tête des e-mails de la plate-forme
  part désormais joint au message (image en ligne) au lieu d'être chargé depuis
  platform.e-ko.rip : les messageries qui bloquent les images distantes ou les font passer par
  un relais l'affichaient cassé. *Cloud: the e-mail header logo is now embedded in the message,
  so it shows even when remote images are blocked.*
- **App mobile : alertes des machines en français.** Les messages de l'imprimante (« printer
  initializing », « pause », « ink low »…) arrivaient en anglais dans les notifications et
  l'onglet Machines : le serveur les traduit. Le démarrage de l'imprimante ne notifie plus.
  *Mobile app: printer alerts now shown in French; printer start-up no longer notifies.*

## [0.33.0] — 2026-11-01

### Ajouté
- **Application mobile de suivi** (iOS, Android ; `clients/mobile/`, Expo). File des sorties
  par machine avec Lancer / Pause / Stop / Relancer / Passer en tête, état des machines
  (encres, rouleau, alertes), historique des alertes, et **notifications push** : nouvelle
  alerte de la machine (capot ouvert, support épuisé…), encre sous 5 % ou vide, machine qui
  ne répond plus puis revient, sortie ou rendu en échec, et en option les fins d'impression.
  Côté serveur : `GET /api/mobile/etat`, `GET /api/mobile/evenements`,
  `POST /api/mobile/appareils` (et `/retirer`), `POST /api/mobile/essai` ; envoi par le service
  push d'Expo (le serveur doit joindre `exp.host` en HTTPS). Voir
  [docs/fr/application-mobile.md](docs/fr/application-mobile.md). Connexion **par le cloud
  E-KO RIP** (OAuth + PKCE) pour suivre l'atelier sans VPN, avec choix du site ; un
  téléphone inscrit par le cloud reste destinataire tant qu'il se réinscrit (30 jours).
  *Mobile monitoring app (iOS, Android) with push notifications of machine errors, also
  through the E-KO RIP cloud.*

### Corrigé
- Le code d'erreur `lecture_seule` (rôle cloud en lecture seule) est traduit dans l'interface.
  *The cloud read-only error code is now translated.*

## [0.32.0] — 2026-11-01

### Ajouté
- **Cloud E-KO RIP : notifications.** Les événements des e-mails d'alerte (site hors ligne après
  15 minutes, de retour en ligne, nouvelle app connectée) arrivent aussi par un journal par compte
  que les apps de bureau interrogent chaque minute (`GET /api/moi/notifications`), par push
  mobile Expo (`POST /api/moi/push`) et par Web Push dans le navigateur (VAPID, chiffrement
  `aes128gcm` en Rust pur, service worker `/sw.js`, carte « Notifications sur cet appareil » dans
  « Mon compte »). Le portail propose les notifications après la première connexion, et les apps
  demandent l'autorisation juste après la première connexion au cloud. Voir `docs/fr/cloud.md`.
  *Platform notifications: per-account journal for desktop apps, Expo mobile push and browser Web
  Push (VAPID, pure Rust), offered at first sign-in.*
- **Cloud E-KO RIP : e-mails de la plate-forme.** Mot de passe oublié (lien d'une heure),
  confirmation de l'adresse à l'inscription (rattacher un serveur l'exige), alerte « site hors
  ligne depuis 15 minutes » puis « de retour en ligne », e-mail de sécurité à chaque nouvelle app
  connectée, résumé hebdomadaire par site le lundi 8 h (heure de Paris), en HTML sobre avec
  version texte. Envoi par SMTP (réglages dans Administration › E-mails ou `EKO_CLOUD_SMTP_*`),
  expéditeur `no-reply@e-ko.fr` ; cases d'abonnement dans « Mon compte ». Voir
  `docs/fr/cloud.md`.
  *Platform e-mails: password reset, address confirmation, offline/back-online alerts, new-app
  notice, weekly per-site summary; SMTP configured in Administration.*
- **Cloud E-KO RIP : « Se connecter au cloud » depuis les apps.** Connexion au compte de la
  plate-forme par le navigateur (OAuth 2 + PKCE), liste des sites du compte, ouverture d'un
  serveur RIP sans second mot de passe : le rôle sur le site (portail) donne les droits sur le
  RIP. Apps connectées visibles et révocables dans « Mon compte ». Voir `docs/fr/cloud.md`.
  *Cloud sign-in from the apps (OAuth 2 + PKCE): platform account, site list, no second
  password on the RIP server.*
- **Clients Mac et Linux : notifications du cloud.** Tant qu'un compte cloud est connecté (même
  sur un serveur local), l'app interroge `GET /api/moi/notifications` chaque minute et affiche une
  notification système (site hors ligne ou de retour en ligne, nouvelle app) ; le clic ouvre le
  site concerné, sinon le lien. Le curseur est mémorisé, sans rattrapage à la première
  interrogation. Mac : autorisation demandée après la première connexion au cloud ; Linux :
  réglage « Notifications du cloud » (activé par défaut) et toast à la première connexion.
  *Mac and Linux clients: native cloud notifications, polled every minute while a cloud account
  is signed in.*

### Modifié
- **Cloud E-KO RIP : sens montant du tunnel en requêtes POST (`eko-tunnel/2`).** Le frontal
  d'o2switch garde pour lui ce que le serveur RIP envoie dans le WebSocket : le tunnel
  s'établissait puis tombait au bout de 45 s. Le serveur RIP envoie maintenant ce sens par
  petites requêtes `POST` numérotées, le WebSocket ne portant plus que le sens descendant. La
  plate-forme ne choisit ce mode que si le serveur le propose ; les serveurs 0.31 restent en
  `eko-tunnel/1`. *Tunnel upstream as numbered HTTP POSTs (eko-tunnel/2), for front ends that
  buffer the WebSocket upstream.*
- **Cloud E-KO RIP : le tunnel passe en WebSocket.** Le serveur RIP ouvre un WebSocket
  ordinaire (sous-protocole `eko-tunnel/1`) qui porte la même connexion HTTP/2 qu'avant ; il
  traverse ainsi les frontaux des hébergements mutualisés (LiteSpeed, Passenger). La
  plate-forme accepte encore l'ancien tunnel des serveurs 0.30. Nouveau lanceur Node.js
  (`cloud/o2switch/app.js`) pour héberger la plate-forme sur o2switch. Voir
  `docs/fr/cloud.md`.
  *Cloud tunnel now runs over a standard WebSocket (works behind shared hosting front ends);
  old tunnels still accepted; Node.js launcher for o2switch.*

## [0.31.0] — 2026-11-01

### Ajouté
- **Découverte automatique du serveur sur le réseau local.** Le serveur s'annonce en DNS-SD
  (`_eko-rip._tcp`, nom de la machine, version) ; les clients Mac, Linux et Tauri
  (Windows) listent les serveurs trouvés sur l'écran de connexion, un clic suffit. La saisie
  de l'adresse reste possible (et seule proposée si rien n'est trouvé). Désactivable côté
  serveur par `EKO_RIP_ANNONCE=0`. Voir `docs/fr/installation-client.md`.
  *Automatic LAN discovery of the server (DNS-SD); manual address entry kept as a fallback.*

### Modifié
- **Cloud E-KO RIP : une adresse par site.** Chaque serveur rattaché est servi sur sa propre
  origine, `https://<site>.platform.e-ko.rip` : elle se saisit telle quelle dans les clients
  Mac, Linux, Windows et mobile, et l'interface d'administration fonctionne dans un navigateur.
  Cookies du portail en `__Host-` ; certificats à la demande autorisés par
  `GET /api/certificat` (Caddy `on_demand_tls`). L'ancienne forme `/s/<site>` reste servie
  pour l'API.

### Corrigé
- **Rendus bloqués sous Ubuntu 26.04.** AppArmor 5 y confine Ghostscript (profil `gs`) et lui
  interdit de lire `/var/lib/eko-rip` : tout rendu échouait (« Permission denied » sur
  `source.pdf`, 0 page). Le paquet serveur ouvre désormais les travaux du RIP à ce profil
  (`/etc/apparmor.d/local/gs`) et le recharge à l'installation ; retiré à la purge.
  *Renders failed on Ubuntu 26.04: AppArmor 5 confines Ghostscript; the server package now
  grants it access to the RIP jobs folder.*

## [0.30.0] — 2026-10-31

### Ajouté
- **Statistiques anonymes d'installation.** Le serveur et les clients Mac et Linux envoient à
  `platform.e-ko.rip/api/ping`, à l'installation, à chaque mise à jour puis chaque semaine, un
  identifiant aléatoire, le type de poste, l'OS, la version (et pour le serveur le nombre de
  machines et de réglages), même sans rattachement au cloud. Désactivable dans Système ou par
  `EKO_TELEMETRIE=0`. La plate-forme tient le registre et ses statistiques
  (`eko-rip-cloud installations`, `GET /api/installations`). Voir
  `docs/fr/statistiques-anonymes.md`.
- **Rapports de bug.** « Signaler un problème » dans les clients Mac et Linux et dans Système ;
  rapports automatiques (plantage, rendu ou sortie en échec, rendu anormalement long) sur
  accord de l'administrateur, demandé à la première ouverture. Journal du serveur joint avec
  chemins, noms de fichiers et e-mails masqués, gardé en privé 90 jours sur la plate-forme ;
  issue GitHub ouverte automatiquement sans journal ni e-mail, une seule par erreur
  automatique répétée. Voir `docs/fr/rapports-de-bug.md`.
- **Cloud E-KO RIP, lot 1 : accès à distance sans VPN ni port ouvert.** Nouvelle plate-forme
  `eko-rip-cloud` (paquet à part, `platform.e-ko.rip`) : le serveur RIP lui ouvre un tunnel
  sortant et elle y fait passer les requêtes des postes et de l'app mobile, à
  `https://platform.e-ko.rip/s/<site>`. Rattachement depuis Système › Cloud E-KO RIP par un
  code court à valider sur la plate-forme. Jamais sans compte ; ni pont ERP, ni renvoi, ni
  réglages du pont ou du cloud par le tunnel ; cookies et pages des ateliers isolés les uns des
  autres. Voir `docs/fr/cloud.md`.
  *E-KO RIP Cloud step 1: remote access without VPN or open port, through an outgoing tunnel
  from the RIP server to platform.e-ko.rip; pairing by short code.*
- **Cloud E-KO RIP, lot 2 : le portail** de `platform.e-ko.rip`. Inscription libre ou connexion
  Google / Facebook ; « Mes sites » (rattacher un serveur par son code, état en ligne, retirer) ;
  « Mon compte » (liaisons, suppression) ; administration (clés Google et Facebook avec les URL de
  retour à déclarer, sites, comptes suspendus) ; CGU, mentions légales et politique de
  confidentialité (SAS GOLDEN PRINT). Formulaires protégés (origine, jeton par session),
  blocage après 5 échecs, limites par adresse, en-têtes de sécurité.
  *E-KO RIP Cloud step 2: the platform portal (sign-up, Google/Facebook sign-in, sites, account,
  admin with OAuth keys and callback URLs, legal pages).*
- **Étalonnage du gris de type G7** (feuille de route 8.10), côté serveur. Le serveur
  fournit une mire, une rampe CMY et une rampe noire. À partir de ses mesures, il calcule
  les écarts au gris cible et les courbes de correction C, M, Y et K. Il garde aussi
  l'historique des itérations, où la meilleure reste même si une suivante est moins
  bonne. Les courbes s'appliqueront au rendu avec la linéarisation par mode. L'écran
  viendra avec les clients natifs.
  *G7-style grey calibration: chart, correction curves, iteration history keeping the best
  one.*
- **Pont ERP : travaux liés, opérateur et réimpression** (feuille de route 7.8). L'ERP peut
  envoyer les parties d'un même **groupe** avec leur rang : elles passent dans la file d'un
  bloc et dans l'ordre, même si leurs rendus finissent dans le désordre. Deux actions
  s'ajoutent : **affecter l'opérateur** d'un dossier, et **faire réimprimer** un dossier (ou
  une seule page) sans refaire le rendu. L'inventaire des supports et le journal des
  machines passent déjà par les événements existants ; la documentation du pont le précise.
  *ERP bridge: linked jobs kept together and in order, operator assignment and reprint
  actions.*
- **Planche manuelle** (feuille de route 5.10), côté serveur. Une planche peut maintenant
  recevoir des **copies posées à la main** (coin en mm, angle, **verrou**), calées sur une
  **grille** et **aimantées** aux bords voisins, avec un refus en cas de chevauchement ou de
  sortie de laize. Elle peut aussi suivre un **gabarit de cellules** (cases fixes, une copie
  centrée par case, gabarits gardés par nom dans `/api/gabarits` et dans la sauvegarde), ou
  des **données variables** : une copie par ligne d'un CSV, avec des textes posés sur la
  page. L'écran viendra avec les clients natifs.
  *Manual sheet: hand-placed copies with lock, grid and snapping; cell templates; variable
  data from a CSV.*
- **Deux seuils d'espace disque** (feuille de route 0.8) : sous le seuil bas
  (`EKO_RIP_SEUIL_ALERTE_MO`, 20 Go par défaut), chaque nouveau travail porte l'alerte
  « disque presque plein » ; sous le seuil critique (`EKO_RIP_SEUIL_LIBRE_MO`), un fichier
  déposé en dossier surveillé n'est plus mis de côté dans `refuses/` : il devient un travail
  en erreur `espace_insuffisant`, avec son motif, à relancer une fois la place faite.
  `/api/systeme` donne `seuil_alerte` et `disque_niveau` (`ok`, `bas`, `critique`). Option
  `EKO_RIP_PURGER_ERP_FAITS=1` : un travail venu de l'ERP est effacé dès qu'il est fait.
  *Low and critical disk thresholds; hot-folder jobs refused for space show as jobs in error;
  optional purge of ERP jobs once done.*
- **Rappels de recalibration** (feuille de route 8.5), par imprimante : rappel 14 jours
  après le dernier étalonnage, étalonnage périmé à 3 mois, et rappel dès qu'une poche
  d'encre est changée (hausse d'au moins 10 points dans les relevés SNMP), qu'un nouveau
  lot ou une maintenance est saisi. Jamais bloquant. Routes
  `/api/machines/{id}/recalibration`, `/api/machines/{id}/etalonnage`,
  `/api/machines/{id}/recalibration/evenement` et `/api/recalibrations` ; gardé dans
  `etalonnages.json`.
  *Recalibration reminders: 14 days, 3-month limit, ink pouch change seen over SNMP,
  new batch or maintenance.*
- **Empilement de couches** (feuille de route 2.10) : réglage `empilement` de la demande,
  jusqu'à 5 couches posées dans l'ordre déclaré (`couleur`, `blanc`, `argent`), par exemple
  blanc-couleur-blanc pour une vitrophanie vue des deux côtés ou couleur-couleur pour un
  rétroéclairé jour/nuit. L'envoi Epson (`envoi.json` en mode Dossier) liste les passages
  dans cet ordre ; une couche sans sa plaque, ou une plaque qu'aucune couche ne pose, est
  refusée. Sans empilement, le réglage dessous / dessus reste en vigueur. Le pilote direct
  n'imprime encore qu'un passage. Champs `empilement` et `reechantillonnage` aussi lus
  à l'envoi d'un fichier.
  *Ordered multi-layer printing (e.g. white-colour-white) in the Epson output.*

### Corrigé
- Un PDF abîmé dont une page est son propre « parent » ne bloque plus les dossiers
  surveillés : la recherche du format s'arrête au bout de 32 niveaux. Le format prend aussi
  le cadrage hérité (CropBox) avant la MediaBox de la page, comme le veut la norme.
  *A damaged PDF whose page is its own parent no longer stalls hot folders; inherited CropBox
  wins over the page MediaBox.*
- Trois lectures d'octets écrites autrement pour que `cargo clippy` repasse sans erreur avec
  Rust 1.99 (règle `chunks_exact_to_as_chunks`), sans changement de comportement.
  *Clippy clean again on Rust 1.99.*
- Dossiers surveillés : un fichier refusé est rangé sous `nom-2`, `nom-3`… au lieu d'écraser,
  dans `refuses/`, un refus précédent du même nom et sa raison.
  *A rejected file no longer overwrites an earlier rejection of the same name.*
- Balise `{support}` : à nom égal, c'est le support de l'imprimante retenue qui est pris (même
  si `{machine}` vient après dans le motif), et plus le premier de ce nom dans le catalogue.
  *`{support}` picks the media of the chosen printer when two share a name.*
- Pont ERP : une action reçue pendant le rendu d'un travail (opérateur, échéance, suspension,
  annulation) n'est plus effacée par la fin du rendu.
  *ERP actions received while a job renders are no longer lost when the render ends.*
- Renvoi vers un autre RIP : le jeton enregistré n'est plus repris quand l'hôte ou le port
  de la machine change ; il faut le ressaisir. *The stored forwarding token is no longer
  reused when the host or port changes.*
- La balise `{repetition}` met aussi en file une découpe par impression répétée, plus une
  seule. *Repeated prints each get their cut.*
- Renvoi : un flux reçu d'un autre RIP ne peut plus viser une machine qui renvoie
  elle-même vers un troisième (`renvoi_en_chaine`), notre jeton ne sert plus de relais.
  *No chained forwarding through this RIP.*

*Added: E-KO RIP Cloud (remote access without VPN through platform.e-ko.rip, pairing by
code, portal), anonymous installation statistics (opt-out), bug reports ("Report a problem"
in the Mac and Linux clients, opt-in automatic reports with masked server log, GitHub issue
without log or e-mail), G7 grey calibration and other roadmap items.*

## [0.29.0] — 2026-10-30

### Ajouté
- **Nouveaux clients natifs Mac et Linux** : de vrais logiciels à la place de la page
  HTML ouverte dans le client Tauri. Sur Mac, une application SwiftUI universelle (Apple
  Silicon et Intel), signée et notarisée par Apple ; sur Linux, une application GTK 4 /
  libadwaita, toujours dans le paquet `e-ko-rip-center` du dépôt APT. Fenêtre à trois
  volets (barre latérale, file des travaux, inspecteur), mode clair et sombre, glisser-déposer
  des fichiers avec choix du réglage, aperçu, impression, relance, épreuve TIFF, machines,
  système et notifications de fin de travail. Nouvelle icône. Les écrans d'administration
  (supports, règles, tarifs, pont ERP, sauvegarde) s'ouvrent pour l'instant par le menu
  **Administration…**, dans une fenêtre à part ; Windows suivra.
- **Rééchantillonnage lissé des images** (feuille de route 9.15) : réglage `reechantillonnage`
  de la demande, `proche_voisin` (par défaut, pixels francs) ou `lisse` (filtre cubique de
  Ghostscript) pour les photos et dégradés agrandis. Mire 100 ppi agrandie ×4 : 48,6 dB de
  PSNR contre 30,2 dB. Repris par les planches d'imbrication et le BAT. Réglable par l'API
  en attendant les nouveaux clients.
  *Smooth (cubic) image resampling option for upscaled raster images.*
- **Épreuve TIFF après RIP** (feuille de route 9.13) : bouton **Épreuve TIFF** et route
  `/api/travaux/{id}/pages/{n}/epreuve.tif` ; TIFF des plaques rendues en valeurs machine
  (CMJN, profil du support) ou colorimétrique (RVB), tons directs gardés en canaux,
  aplatis ou supprimés, plafond de taille (la définition baisse, la taille physique reste
  exacte, pour certifier les cotes d'un lé). Réglage `epreuve` pour la faire d'office
  après le rendu, et **épreuve seule** (`epreuve_seule`) : rien ne part à l'impression.
- **Envoi avec un réglage enregistré** : champ `reglage` de `POST /api/travaux` ; le
  serveur applique lui-même le réglage nommé (refus `reglage_inconnu` sinon). Base des
  nouveaux clients natifs Mac et Linux (`docs/clients-natifs.md`).

*Added: TIFF proof after RIP (device CMYK or colorimetric RGB, spot colours as channels,
flattened or removed, size cap keeping exact physical size), made on demand or after
rendering, and a proof-only option that never prints. Upload with a saved preset
(`reglage` field). New native Mac (SwiftUI, signed and notarised) and Linux (GTK 4)
clients replace the HTML page in the Tauri window; new icon.*

## [0.28.0] — 2026-10-28

### Ajouté
- **Canal alpha → plaque blanc ou vernis** (feuille de route 9.12) : réglage « Canal alpha »
  de la section Blanc ; le détourage d'un PNG ou d'un TIFF donne une plaque `White` ou
  `Varnish` qui suit le masque alpha, posée en surimpression.

*Added: alpha channel of a PNG/TIFF → White or Varnish plate following the cut-out.*

## [0.27.0] — 2026-10-28

### Ajouté
- **Estimation d'un dossier pour l'ERP** (pont, lot R4 ; feuille de route 7.6) : à la
  demande de l'ERP, le RIP répond par `travail.estimation` avec les chiffres de la fiche des
  travaux rendus du dossier, copies comprises (surface, encre par plaque, durée), et la
  longueur de rouleau de toutes les copies imbriquées sur la laize chargée. Aucun montant.
  Pour un devis, l'ERP peut aussi envoyer un fichier à estimer : le RIP le rend à part (ni
  liste ni file), l'estime de la même façon, puis l'efface.
- **Actions de l'ERP sur la file** (pont, lot R3.2 ; feuille de route 7.7) : l'ERP peut
  suspendre, reprendre, annuler, passer en tête ou changer l'échéance d'un dossier
  (`ref_erp`). Le RIP l'applique aux sorties encore en attente ou suspendues de ses travaux,
  laisse telles quelles celles déjà lancées, et répond par `travail.action` ; un dossier déjà
  imprimé ne s'annule pas, il se signale (`deja_imprime`).
- **Réception des travaux de l'ERP** (pont, lot R3 ; feuille de route 7.3) : le RIP télécharge
  les fichiers que l'ERP lui envoie (signés, SHA-256 vérifié), en fait des travaux au réglage
  enregistré désigné, avec la référence du dossier, les copies et l'échéance dans la fiche,
  et l'accuse à l'ERP ; un envoi impossible part en `travail.refuse` avec son code. Un envoi
  reproposé ne fait jamais deux travaux.
- **Dépôt APT des postes Linux** sur `https://apt.e-ko.fr/rip/` : installation par
  `wget -qO- https://apt.e-ko.fr/rip/installer | sudo sh`, puis mises à jour par
  `sudo apt update && sudo apt upgrade`. Publication : `outils/publier-depot.sh`.
- **Bascule des encres claires par mode** (feuille de route 8.11) : trois préréglages à
  nous, douce, équilibrée et franche, et l'encre totale du mode (`/ franche / 260 %`),
  appliqués par le pilote direct de l'Epson.
- **Limite d'encre totale proposée** à partir d'aplats mesurés (L*), à valider à la main,
  et **mire de linéarisation CGATS** resserrée dans les hautes lumières.
- Feuille de route de parité et notes rangées dans `docs/feuille-de-route/`.
- **Dossier automatique `entrees-auto/`** (feuille de route 9.1) : le réglage vient de la
  première règle qui prend le fichier, par motif de nom (`BACHE_*`) et format de la première
  page d'un PDF ; règles éditées dans Système et gardées dans la sauvegarde.
- **Tons directs des TIFF** (feuille de route 9.2) : chaque canal en plus devient sa
  plaque, en surimpression ; `Spot1`, `White` ou `Blanc` donne la plaque de blanc ; les
  canaux de sélection de Photoshop sont ignorés. Sens des valeurs à confirmer sur un
  fichier de l'atelier.
- **Une page par travail** et **Refuser si une police manque** (feuille de route 9.3),
  cases du panneau d'envoi gardées dans le réglage : un PDF de plusieurs pages devient un
  travail par page (« fichier (p. 2/5) ») ; un fichier dont une police n'est pas
  incorporée, hors 14 polices de base, est refusé (`polices_manquantes`).
- **Ports IPP et renvoi** (feuille de route 9.4) : une machine peut sortir par IPP
  (Print-Job brut vers une file CUPS ou une imprimante, adresse `ipp://…` montrée à
  l'écran) ou par renvoi vers un autre E-KO RIP Center, qui passe le flux à sa machine
  (jeton `eko-rip-serveur renvoi jeton`, jamais réaffiché). L'Epson imprime en direct par
  les deux.
- **Documentation** (feuille de route 9.7) : glossaire FR/EN (`docs/fr/glossaire.md`,
  `docs/en/glossary.md`), aide par machine (Epson, Kona, Graphtec, Roland, connexions :
  `machines.md`) et exigences du poste serveur (SSD dédié aux données, onduleur, IP fixes,
  réseau) dans l'installation du serveur.
- **Compteurs de file** (feuille de route 9.6) : colonne **Tampon** des machines (poids des
  plaques à envoyer) et, sous le tableau, tampon total et % du disque occupé ; `tampon` dans
  `/api/systeme`, `poids` de chaque sortie à passer dans `/api/file`.
- **Épreuve sur une 2e machine** (feuille de route 9.5) : liste **BAT sur…** de la page ;
  la copie « nom-BAT » part sur la machine d'épreuve, l'original attend suspendu
  (« Attend le BAT ») jusqu'à **Reprendre**.
- **Motif à balises du nom** (feuille de route 9.10) pour `entrees-auto/` :
  `{nom}__{machine}__{reglage}__{copies}` lit dans `Affiche__epson__bache__30.pdf` le
  réglage, la machine et les copies ; aussi `{support}`, `{repetition}`, `{laize}`,
  `{echelle}`, `{largeur}`, `{hauteur}`. Un nom hors motif passe par les règles avec une
  alerte, jamais refusé en silence ; motif édité dans Système (`/api/balises`), gardé dans
  la sauvegarde.
- **Rendus en parallèle** (feuille de route 9.11) : plusieurs travaux rendus à la fois (un
  par cœur, 4 au plus, `EKO_RIP_RENDUS`) ; les arrivées des dossiers surveillés et de l'ERP
  partent en file dans leur ordre de dépôt, un envoi depuis l'écran passe devant elles.
  **Rendus simultanés** dans Système, `rendus` dans `/api/systeme`.
- **Très grands formats** (feuille de route 9.16) : une page dont le composite de
  Ghostscript dépasserait 3 Go (bâche 1,6 × 3 m à 720 dpi) est rendue par bandes, puis
  ses plaques sont recollées point pour point ; une plaque de plus de 3,5 Go est écrite en
  BigTIFF. Le rendu de ces pages échouait au-delà de 4 Go.

*Added: signed online APT repository for Linux clients; `outils/publier-depot.sh` publishes. Per-mode light-ink
switch presets and total ink limit; proposed ink limit from measured patches; highlight-dense linearisation chart. Automatic hot folder with name-pattern and page-size rules. TIFF spot colour channels as plates. One page per job, and refuse files with missing fonts, as preset options. IPP output port and forwarding to another E-KO RIP. Proof copy on a second machine, original held. Queue counters: spool weight per machine, disk use. FR/EN glossary, help by machine, server PC requirements. Tagged file name pattern for the automatic folder (preset, machine, media, copies, repetition, roll width, scale, size). ERP bridge: jobs sent by the ERP (signed download, SHA-256 checked), ERP actions on the queue (hold, resume, cancel, priority, due date) and estimates of an order or of a file before sending (area, ink per plate, duration, nested roll length; no amounts). Parallel rendering (`EKO_RIP_RENDUS`), queued in arrival order, manual uploads first. Very large pages rendered in bands and joined (BigTIFF over 3.5 GB) instead of failing past 4 GB.*

## [0.26.0] — 2026-10-25

### Corrigé
- **TIFF de Photoshop** : quand l'en-tête TIFF donne une résolution sans unité, la vraie est
  lue dans les données de Photoshop (une affiche de 891 × 1260 mm à 300 ppi sortait à
  3,7 × 5,2 m, et son rendu dépassait le délai).
- Une transparence partout opaque (PNG, TIFF) ne devient plus un masque : rendu plus rapide.

*Fixed: Photoshop TIFF resolution read from its image resources when the TIFF header has no
unit; fully opaque alpha no longer becomes a soft mask.*

## [0.25.0] — 2026-10-25

### Ajouté
- **Progression de l'envoi** : un cadre (bas droite) donne le nom du fichier, une barre, les
  Mo envoyés, le pourcentage et le temps restant, puis indique la conversion côté serveur ;
  un gros fichier (plusieurs Go) ne laisse plus l'écran sans réaction.

*Added: upload progress panel (file name, bar, MB, %, time left, then server-side conversion).*

## [0.24.0] — 2026-10-25

Images en entrée. Publiée sans la CI.

### Ajouté
- **Images TIFF, PNG et JPEG** acceptées (envoi, dossiers surveillés) : converties en PDF
  d'une page à leur taille réelle (résolution du fichier ; sans résolution : 72 ppi, signalé),
  écrit en flux sans charger l'image entière ; CMJN, RVB ou gris, 8 ou 16 bits, profil ICC
  repris, transparence en masque (pas d'encre), JPEG repris tel quel. Refus avec un message :
  TIFF à palette, YCbCr, Lab ou à plans séparés, PNG entrelacé. Canaux de tons directs d'un
  TIFF ignorés et signalés pour l'instant.

### Modifié
- Taille maximale d'un fichier reçu : 8 Go par défaut (`EKO_RIP_MAX_MO=8192`).

*Added: TIFF, PNG and JPEG input, streamed into a one-page PDF at real size (CMYK/RGB/grey,
8/16 bits, ICC kept, transparency masked, JPEG passed through). Changed: 8 GB upload limit.*

## [0.23.0] — 2026-10-25

Vue Production : clic droit, colonnes, glisser-déposer. Publiée sans la CI.

### Ajouté
- **Clic droit** : sur une ligne (actions de file de la sortie, puis celles de la barre
  d'outils), sur une machine (n'afficher qu'elle, son état, relire l'Epson, la configurer),
  sur l'en-tête d'un tableau (colonnes à montrer ou masquer, gardées par le poste).
- **Glisser-déposer** dans « À imprimer » : une sortie en attente ou suspendue prend la place
  d'une autre de la même machine.

*Added: right-click menus (rows, machines, headers), column choice kept per computer,
drag and drop to reorder the queue.*

## [0.22.0] — 2026-10-25

Écran principal refait : une seule vue de production. Publiée sans la CI ; l'écran est servi
par le serveur, les clients en place restent valables.

### Modifié
- **Vue Production** (remplace Travaux et File d'attente) : machines en haut (état, support
  chargé, encres de l'Epson, file, durée ; un clic filtre sur la machine), **À imprimer** (la
  file dans son ordre, puis les travaux non envoyés, avec une colonne d'actions de file :
  en tête, monter, descendre, suspendre, reprendre, annuler, refaire, restaurer, retirer),
  **Imprimés** repliable (fin, relevé d'encre et de support).
- **Inspecteur à onglets** : Travail, Machine, Réglages (déposer un fichier sur un réglage
  l'importe avec ce réglage), Journal (messages de l'écran).
- Barre du haut : Production et Système remplacent le volet gauche ; sous 1360 px, les
  outils gardent leur symbole et leur nom passe en bulle.

*Changed: single Production view (machines on top, to-print queue with action buttons,
collapsible printed list), tabbed inspector (Job, Machine, Settings with drop-on-setting
import, Log), navigation moved to the top bar.*

## [0.21.0] — 2026-10-25

Pont ERP (canal sortant) et tons directs. Publiée sans la CI ; le client macOS 0.19.0 et les
clients 0.16.0 restent valables (l'écran est servi par le serveur).

### Ajouté
- **Pont ERP, lot R2** : journal des événements numérotés (rejouables après coupure), canal
  sortant HTTPS vers l'ERP (une requête par seconde au plus, `429` suivi de `Retry-After`),
  catalogue (machines, supports, modes, préréglages, découpeuses), états des travaux et des
  sorties, consommation réelle en fin d'impression et de découpe, et **état des machines**
  (`machine.etat` : encres, rouleau, support chargé, chauffages, alertes). Aucun montant.
- **Table des tons directs** (Système > Tons directs) : nom exact, alias, couleur Lab ; import
  du nuancier Lab d'un fournisseur (CSV `nom;L;a;b`). Un ton de la table est imprimé en CMJN
  d'après sa couleur Lab (profil de sortie du travail), l'aperçu la montre et le travail le
  signale. **Intention propre aux tons directs** : celle du serveur, ou celle du réglage ou du
  travail.
- Un ton direct ni encre, ni découpe, ni dans la table est signalé dès le rendu, page par
  page, et noté dans Système (« Ajouter » le fait entrer dans la table).

### Corrigé
- Contrat du pont : après une coupure, un travail en cours passe en échec (`interrompu`).
- Deux tests instables stabilisés (rafale du pont sous charge, réglages de découpe globaux).

*Added: ERP bridge outbound channel (numbered events, catalogue, job/output states, real
consumption, machine state; rate-limited), spot colour table (exact names, aliases, Lab, CSV
import) printed in CMYK from Lab with its own rendering intent, missing spot colours flagged
per page and logged. Fixed: interrupted jobs reported as failed; two flaky tests.*

## [0.20.0] — 2026-10-25

Finitions de l'éditeur, découpe complète, imbrication automatique, consommation réelle.
Publiée sans la CI ; client macOS 0.19.0 et clients 0.16.0 toujours valables.

### Ajouté
- **Finitions** (éditeur et envoi) : traits de coupe, croix, contour, repères de pli et de
  couture (styles de trait), fond perdu (couleur, premier pixel, miroir, duplication), œillets
  par quantité ou espacement (4 formes), étiquette en marge, QR code avec balises ; annuler /
  rétablir (50 pas) ; filtres couleur par travail (courbes C M J N, luminosité, saturation,
  avant/après, export vers un réglage) et remplacement de couleur.
- **Découpe** : préfixes de découpe réglables ; une couche par nom de ton, avec le réglage de
  coupe du même nom ; ordre et activation des couches, enregistrés ; alertes de contrôle
  préalable ; coupe seulement après l'impression ; pré-contrôle de la découpeuse avant
  d'imprimer ; mise en coupe (rotation, flèche d'avance ; en découpe seule : miroir, échelle,
  copies X/Y) ; contour automatique, retrait, décalage, extension de l'image près des tracés ;
  tracés ouverts et tri ; coupe dès l'arrivée et archive après coupe ; détourage automatique ;
  fond sous repères, compensation de cintrage, variantes de machine. Repérage Mutoh : un cadre
  simple de 1,5 m et plus devient multi-cadre.
- **Imbrication automatique dans la file** : stratégies (un par un, groupé, économie),
  déclencheurs (minutes, inactivité, m², longueur cible ou maxi, rangée pleine), regroupement
  par support, mode, découpeuse et réglages de coupe, planche en préparation visible dans la
  file, contour de planche et marges, purge, justification ; **fiche travail** (commande,
  client, quantité, échéance = priorité) ; **pages à ne pas imprimer** ; une planche abandonnée
  rend ses travaux à la file et ne peut plus être relancée (pas de double impression).
- **Consommation réelle par impression** : encre et support relevés au début et à la fin
  (« < 7 ml » sous la précision de l'imprimante), gâche, journal des impressions (90 jours),
  rapport CSV du réel et rapport CSV des estimations, facteurs de correction proposés et
  appliqués sur validation, encre estimée en comptant les points du tramage.

### Corrigé
- Les réglages de découpe du serveur (`decoupe.json` : préfixes, options) sont repris par la
  sauvegarde de la configuration et par la copie faite avant une mise à jour.
- Textes de l'écran : origine Y de l'Epson comptée après la tête vide de 20 mm ; note de la
  connexion Dossier de l'Epson (le pilote direct existe : connexion Réseau) ; « Reprendre »
  au lieu d'un bouton « Couper maintenant » inexistant.

### Documentation
- Doc d'utilisation (FR, EN) et d'administration à jour de tout ce qui est livré depuis la 0.14 :
  supports et modes, pilote direct de l'Epson, éditeur visuel, lés et tuilage, découpe.

*Added: finishing (marks, bleed, grommets, label, QR, undo, colour filters), full cutting
workflow (layers by name, pre-checks, cut after print, transforms, contours, auto-path, multi
frame from 1.5 m), automatic nesting in the queue with job ticket and excluded pages, actual
consumption per print with journal, reports and correction factors.*

## [0.19.0] — 2026-10-25

**Premier tirage par notre propre pilote de l'Epson**, et l'éditeur visuel prend forme.
Publiée sans la CI ; les clients de bureau de la 0.16.0 restent valables.

### Ajouté
- **Pilote direct de l'Epson SC-S80600** (connexion « Réseau », port 9100) : rendu, séparation
  des encres (couples clair/foncé, limite d'encre), tramage 4 tailles de point, flux ESC/P2
  envoyé au fil des bandes ; état suivi par SNMP pendant l'impression, échec si l'imprimante
  est en alerte (capot ouvert…). Premier aplat CMJN imprimé le 25/10, couleurs justes. La
  sortie « Dossier » reste disponible. Tête vide de 20 mm et plafond de 85 % par canal, contre
  les bandes observées au premier tirage (à confirmer au second).
- **Éditeur visuel** (fiche du travail) : vignettes des pages, sélection, couches activables
  (image, découpe en magenta, blanc, argent) ; **recadrage** à poignées et par champs (un cadre
  hors de la page est refusé) ; **taille** proportionnelle ou libre, largeur ou hauteur
  imposée ; **rotation et miroir**, image seule ou image et découpe ; badge « Miroir » dans la
  file.
- **Lés et tuilage** : lés dessinés, frontières déplaçables (lés inégaux), colonnes × rangées,
  zone de soudure sans encre, coupe au milieu du recouvrement, tuiles à ne pas imprimer,
  recouvrement propre à une tuile, ordre d'impression des tuiles.

### Modifié
- La découpe applique la boîte (BBox) des formulaires du PDF, comme le veut la norme.
- L'image d'installation n'est plus publiée sur GitHub : un fichier par version sur le nuage
  d'E-KO (lien dans l'installation du serveur).

*Added: direct Epson SC-S80600 driver (first print on 25/10), visual editor (thumbnails,
selection, layers, crop, size, rotation/mirror), tiles (unequal, rows × columns, weld zone,
per-tile overlap, print order). Changed: form BBox applied to cuts; ISO moved to the E-KO cloud.*

## [0.18.0] — 2026-10-24

Fin de la phase « supports et modes » de la feuille de route. Publiée sans la CI ; les
clients de bureau de la 0.16.0 restent valables.

### Ajouté
- **Paquet support** : exporter un support, ses modes et les réglages qui s'en servent en
  un seul fichier, et l'importer sur un autre serveur (identifiants conservés, réimport sans
  doublon ; refus d'un paquet fait par une version plus récente). Sans profil ICC.
- **Export / import de réglages** choisis (panneau Sauvegarde) ; si le nom existe déjà :
  renommer (« nom 2 ») ou écraser.
- **Pool d'imprimantes** : un même nom de pool sur des machines identiques (même modèle,
  même laize) ; une impression envoyée au pool part sur la première machine prête ; refus
  si les supports chargés diffèrent.

*Added: media package export/import, preset export/import (rename or overwrite), printer
pools.*

## [0.17.0] — 2026-10-24

Fin de la phase « socle » de la feuille de route, et support chargé dans les machines.
Publiée sans la CI (construite sur le serveur de test) ; les clients de bureau ne changent
pas : ceux de la 0.16.0 restent valables.

### Ajouté
- **Support et mode du travail** : à l'envoi, « Support et mode d'impression » ; le mode
  impose la résolution, le support relie aux tarifs ; changer de mode refait le rendu.
- **Support chargé** dans l'Epson, reconnu par son n° de support lu sur l'imprimante, ou
  saisi par l'opérateur (Système) ; **éditeur des supports** de l'Epson (nom, n° dans
  l'imprimante, laize, encres, modes).
- **Attente de support** : une impression attend que le bon support soit chargé, et part
  d'elle-même ensuite ; la laize du rouleau chargé borne la page.
- **Raison d'attente** affichée pour chaque sortie (retenue, machine injoignable, fichier
  manquant, trop large, autre support) ; une sortie bloquée laisse passer les suivantes.
- **Seuil d'espace libre** (`EKO_RIP_SEUIL_LIBRE_MO`, 5 Go par défaut) : purge des plus
  vieux travaux inactifs, et refus anticipé d'un travail qui ne tiendrait pas.
- **Sauvegarde automatique** de la configuration avant chaque mise à jour du paquet
  (`/var/lib/eko-rip/sauvegardes/`).

### Corrigé
- Un dossier surveillé ou de sortie supprimé est recréé et signalé, au lieu d'être ignoré.
- Page d'un travail en cours de rendu : « pas prêt » (409) au lieu de « introuvable ».

*Added: job media and print mode, loaded media (read from the Epson or set by hand), media
editor, wait-for-media, per-output wait reason, free-space threshold, automatic config
backup before package updates. Fixed: missing folders recreated, 409 while rendering.*

## [0.16.0] — 2026-10-24

### Ajouté
- **Pont ERP, lot R1** — contrat `eko-rip-erp/1`, décrit dans `docs/fr/pont-erp.md` :
  - identifiants immuables (`uuid`) des machines, couches de découpe et réglages
    enregistrés, attribués par le serveur ; un identifiant inventé est refusé ;
  - accès machine à machine : jeton de l'ERP créé par `eko-rip-serveur erp jeton`, gardé
    en empreinte seulement, valable sur les seules routes `/api/erp/` (fermées sans lui,
    même en accès libre) ;
  - secret HMAC (`eko-rip-serveur erp secret`) et format de signature des événements
    (`X-EKO-RIP-Signature: t=…,v1=…`) ;
  - modèle d'états publié, lisible par programme : `GET /api/erp/contrat`.

*Added: ERP bridge lot R1 (contract `eko-rip-erp/1`): immutable identifiers, ERP token
limited to `/api/erp/`, HMAC event signature format, published state model.*

## [0.15.0] — 2026-10-24

### Ajouté
- **Grand aperçu façon éditeur** (fiche du travail) : zoom de 25 à 800 % à la molette (le
  point sous le curseur reste fixe), boutons Ajuster et 100 %, outils Main et Loupe (clic,
  Maj+clic, rectangle), règles en mm sur deux bords qui suivent le zoom, position du curseur
  en mm, **laize** visible (média lu sur l'Epson, sinon laize de la machine) avec la partie
  qui dépasse en rouge, calque de découpe superposable ; clavier : + − 0 1 et flèches.
- **Émetteur ESC/P2 de l'Epson SC-S80600** (pas encore branché sur la file) : en-tête,
  réglages 720 × 720, point variable, bandes de 16 lignes en 2 bits compressées PackBits, neuf
  canaux ; contrôlé contre la structure d'un flux reçu par notre machine. Premier essai papier
  à venir.

*Added: editor-style large preview (zoom, hand, magnifier, mm rulers, roll width, cut
overlay, keyboard). Epson SC-S80600 ESC/P2 emitter (not yet wired to the queue).*

## [0.14.0] — 2026-10-24

### Ajouté
- **Supports et modes d'impression par machine** (`supports.json`) : un support porte son
  nom, sa configuration d'encres et sa laize ; un mode porte sa résolution, son nombre de
  passes et son chauffage. Chacun a un identifiant stable, distinct de son nom (renommer ne
  le change pas ; un identifiant inventé est refusé). API `GET/POST
  /api/machines/{id}/supports` (écriture réservée aux administrateurs). Au premier
  démarrage, les supports de `tarifs.json` sont repris (mode 720 × 720 en 8 passes), sans
  toucher aux prix, qui restent dans les tarifs. Compris dans la sauvegarde de la
  configuration.

*Added: media and print modes per machine with stable identifiers (`supports.json`, API
`/api/machines/{id}/supports`), migrated from the price list, included in the backup.*

## [0.13.3] — 2026-10-24

### Corrigé
- Découpe à côté de l'encre sur un PDF avec **CropBox** ou **/Rotate** : l'impression suivait
  la zone visible et le sens de la page, la coupe, l'édition, le repérage, l'imbrication et la
  rotation automatique lisaient la page brute. Chaque PDF est désormais ramené à sa zone
  visible et à son sens dès l'arrivée : une page rognée sort au format de sa zone visible, et
  la coupe tombe sur l'encre.

### Ajouté
- Tests de non-régression de la géométrie (rotation automatique avec marge et repérage, une
  coupe par lé, PDF multipage à formats et boîtes différents, échelle d'un travail tourné,
  cas où la rotation automatique doit s'abstenir) ; chacun échoue si la correction qu'il garde
  est retirée.

*Fixed: cut path off the ink on PDFs with a CropBox or /Rotate (pages are now normalised on
arrival). Added: geometry regression tests.*

## [0.13.2] — 2026-10-24

### Sécurité
- Un fichier des comptes abîmé (coupure de courant) était lu comme « aucun compte » et
  **ouvrait l'accès sans connexion**. Il garde désormais l'accès fermé.

### Corrigé
- Résistance aux coupures des fichiers d'état (file, machines, réglages, tarifs, comptes,
  travaux) : écriture synchronisée sur le disque, version précédente gardée (`.prec`) ; un
  fichier abîmé n'est plus remplacé en silence par une valeur vide (file vide, catalogue
  d'usine) : la version précédente est reprise et **Système** l'affiche.

*Security: a damaged accounts file no longer opens access without login. Fixed: state files
survive power cuts (synced writes, previous version kept and restored, shown in System).*

## [0.13.1] — 2026-10-24

### Corrigé
- Système > Média : « null » s'affichait sous les jauges tant qu'aucune consommation
  n'était relevée (un élément vide passé tel quel à l'affichage).

*Fixed: "null" shown under the ink gauges before any consumption was measured.*

## [0.13.0] — 2026-10-24

### Ajouté
- Consommation réelle de l'Epson : relevé SNMP chaque minute (encres et rouleau), gardé
  quand il change dans `releves/<machine>.jsonl` ; consommation sur 7 jours dans
  **Système > Média** et par l'API `GET /api/machines/{id}/consommation`. Seules les baisses
  comptent (un changement de poche ou de rouleau n'est pas une consommation) ; encre au %
  près.

*Added: actual Epson consumption, read over SNMP every minute (inks and roll), shown over
7 days in System > Media and available through `GET /api/machines/{id}/consommation`.*

## [0.12.1] — 2026-10-24

La 0.12.0 n'a pas été publiée (transfert de l'image de 4 Go en échec dans la CI) : la
0.12.1 la contient en entier, plus les corrections ci-dessous.

### Corrigé
- Mutoh Kona : `/dev/kona` n'était jamais créé (la règle udev mêlait des attributs de
  l'appareil USB et de l'interface dans une même condition, ce qu'udev refuse) ; constaté
  et corrigé sur le serveur de l'atelier.
- Client de bureau : **Supprimer**, la suppression d'un réglage, la restauration et
  l'enregistrement d'un réglage ne faisaient rien (le client n'affiche pas `confirm()` ni
  `prompt()`) : questions dessinées dans la page.
- Menus du client en français (Édition, Présentation, Serveur, Fenêtre), sur macOS et
  Windows.

### Modifié
- Fiche d'un travail : un grand aperçu, les couches (découpe, plaques) derrière le bouton
  **Couches**.
- État d'un travail rendu : **Prêt** (et non « Terminé », qui laissait croire à une
  impression) ; une impression vers une machine sans pilote affiche **Déposée dans le
  dossier (pas imprimée)**.

### Modifié (publication)
- L'image d'installation est déposée directement sur la release par son job, sans
  artefact de 4 Go entre jobs.

*English: 0.12.0 was not published (4 GB image transfer failed in CI); 0.12.1 contains it
plus: Kona `/dev/kona` udev rule fixed, in-page confirmations (the desktop client shows no
confirm()/prompt(), so Delete did nothing), client menus in French, larger job preview with
layers behind a button, clearer states (Ready; left in the folder, not printed).*

## [0.12.0] — 2026-10-24

### Ajouté
- **État de l'Epson** dans Système > Média (SNMP) : longueur restante du rouleau, n° de
  support, niveaux d'encre (OR LK BK C M Y R LC LM CL), chauffages et alertes.
- **Rotation automatique** : une page trop large pour la laize de l'imprimante (repérage
  compris) qui y tient tournée de 90° est tournée seule, avec une alerte.
- **Réglages** d'un travail déjà reçu : tout le panneau de l'import (repérage, coupe, lés,
  blanc, support, couleur…), rendu refait depuis l'original.

### Corrigé
- Clé de traduction `alertes` en double (panneau Epson) qui masquait les alertes de
  pré-vérification ; contrôle des clés en double ajouté à la CI.

*English: Epson status over SNMP (roll length left, media number, ink levels, heaters,
alerts); automatic 90° rotation of a page wider than the printer's roll width; full
settings of a received job (registration, cut, tiles, white, media, colour) with a new
render from the original; fixed a duplicated translation key hiding preflight alerts.*

## [0.11.0] — 2026-10-24

### Ajouté
- Image d'installation, profils avec bureau : **CUPS** (cups, cups-browsed, pilotes
  Gutenprint, réglage des imprimantes) et la suite **ArtCraft** (13 applications d'édition)
  téléchargée pendant l'installation, empreintes vérifiées ; `sudo eko-artcraft` pour
  l'installer ou la mettre à jour ensuite.
- **Imbrication sur la forme** des contours de découpe (option du panneau Planche) : ronds
  en quinconce, triangles tête-bêche, rotations 0/90/180/270° ; l'imposition dessine les
  contours. Sur 8 ronds et 6 triangles en laize 300 mm : 202 mm de rouleau au lieu de 289.
- **Préparation du pilote Epson** : plaques → canaux K C M Y puis WH (`White`, `Blanc`,
  `WH`) ou MS (`Metallic`, `Silver`, `Argent`, `MS`) ; réglage **Blanc ou argent** sous ou
  sur la couleur, par travail ; sortie en dossier par canal avec `envoi.json`. Les tons de
  découpe ne partent jamais ; un autre ton direct, ou blanc et argent sur la même page,
  est refusé à la mise en file avec la raison.
- **Cadres Mutoh Types 2 et 3** (CutServer SF et MF) : codes POSTNET 250 × 20 mm haut et
  bas, numéro à 11 chiffres par page, cadre plein (Type 2), angles de 125 mm et
  repères intermédiaires (Type 3) ; fichier de découpe nommé `Nom_SF|MF_<numéro>.plt`.
  Type 2 éprouvé sur le Kona le 24/10 ; Type 3 à éprouver.
- **Rôles administrateur et opérateur** : l'opérateur travaille (travaux, file, planches)
  sans pouvoir régler le serveur (machines, tarifs, profils ICC, réglages enregistrés :
  refus 403 `admin_requis`, écrans masqués). `utilisateur ajouter <nom> [admin|operateur]` ;
  les comptes existants restent administrateurs.
- **Sauvegarde et restauration de la configuration** (Système, administrateur) : un
  fichier JSON avec machines, tarifs, réglages enregistrés et profils ICC ; restauration
  vérifiée en entier avant d'écrire. Sans les comptes ni les travaux.
- **Décalage de découpe** X / Y par machine (−20 à 20 mm), ajouté au HP-GL envoyé.
- **Motif step & repeat** (panneau Planche) : une page en grille colonnes × rangées, avec
  **demi-saut** en option ; découpe de chaque copie.
- **Durée d'impression estimée** sur la fiche et dans la file (total à passer par
  machine) ; cadence réglable par machine, Epson par défaut d'après sa fiche.
- **Notifications** : fin ou échec d'une sortie dit à l'écran, et au système si permis.
- **Mutoh Kona : impression + découpe éprouvée à l'atelier (24/10)** avec un cadre type 2
  du RIP : envoi comme CutServer (lecture du cadre `AL5`, coins au milieu des traits,
  `PROGSTEP10`, une commande par ligne, outil `SP1`), axes du Kona (X = hauteur de page,
  Y = −largeur), réglages de coupe par machine (vitesse, force, accélération) et par
  travail, option « découpe retournée », `.plt` prêt pour une machine (`?machine=kona`).
- **Flèche d'insertion ▲** dans les cadres Mutoh.
- Réglages de coupe comme CutServer : **valeurs du massicot**, **outil**, **motif de
  découpe** (jusqu'à 10 paires bas/haut) avec **diffusion** aux angles vifs.
- Documentation **Administrer le serveur** (FR/EN) : données, sauvegardes, mises à jour,
  comptes, machines et questions fréquentes.

### Corrigé
- Part de surface utilisée de la planche : aire des contours de découpe, et non plus celle des
  rectangles englobants.

*English: Mutoh Kona print & cut proven in the workshop with a RIP type 2 frame (frame and
barcode read, cut on target): sent as CutServer does (AL5 frame reading), Kona axes,
CutServer-like cut settings per machine (speed, force, acceleration, cutter defaults,
tool, cut pattern with spread), insertion arrow; Epson print preparation (channels,
white/silver layers, cut plates never sent); shape nesting; Kona type 2/3 frames with
POSTNET; administrator/operator roles; configuration backup and restore; cut offset;
step & repeat with half drop; print time estimate; notifications; administration guide
and FAQ; full ISO installation tested in CI; ArtCraft and CUPS on desktop profiles.*

## [0.10.0] — 2026-10-24

### Ajouté
- **Catalogue de machines** (`machines.json`, `GET/POST /api/machines`) : modèle (Epson
  SC-S80600, Mutoh Kona, Graphtec FC7000, Roland VersaCAMM), laize, connexion (série,
  réseau TCP, fichier de périphérique, dossier), adresse SNMP, pas de découpe. Sans fichier :
  l'Epson et le Kona d'origine.
- Découpe vers n'importe quelle découpeuse du catalogue : HP-GL converti au pas de la
  machine (0,01 mm Kona, 0,025 mm par défaut ailleurs), envoi série, réseau ou fichier.
  Graphtec FC7000 et Roland VP : à éprouver à l'atelier (protocoles non publiés en détail).
- Éditeur du catalogue dans Système > Machines (ajouter une Graphtec, une Roland…).
- Répartiteur unique de la file pour toutes les machines ; une imprimante-découpeuse
  (Roland) reçoit l'impression puis la découpe suspendue.

### Modifié
- **Image d'installation : Ubuntu 24.04 LTS** au lieu de Debian, avec trois profils au
  démarrage : serveur + client sur ce PC (petit atelier), serveur + bureau Ubuntu, serveur
  seul. Installation automatique (nom et mot de passe demandés, effacement du disque
  confirmé). Publiée en morceaux de 1,9 Go (limite de 2 Go des releases) avec l'empreinte
  de l'image entière.
- Le client se connecte tout seul au serveur local (`localhost:8640`) au premier lancement
  s'il y en a un.
- **Nouvelle interface façon file de RIP** : barre d'outils (Importer, Imprimer, Découper,
  Éditer, BAT, Relancer, Supprimer sur le travail choisi), barre latérale (vues, machines du
  catalogue avec leur file, réglages enregistrés), tableau des travaux, inspecteur à droite,
  import en fenêtre ; thème sombre par défaut, clair au choix. Les boutons d'impression et
  de découpe et les colonnes de la file viennent du catalogue de machines.
- `GET /api/machines/epson/media` devient `GET /api/machines/{id}/media`.
- **On travaille seulement depuis le client** : un navigateur ouvert sur l'adresse du
  serveur ne voit qu'une page d'état (version, machines, adresse à saisir dans le
  client) et l'API lui répond 403 (`client_requis`). Le client s'annonce par son
  User-Agent (`EKO-RIP-Client/`). `EKO_RIP_ACCES_NAVIGATEUR=1` rouvre le navigateur pour le
  développement. ⚠️ Mettre à jour les clients avec le serveur.

*English: machine catalogue (Epson, Mutoh Kona, Graphtec FC7000, Roland VersaCAMM VP;
serial, TCP, device or folder connection; SNMP; cut step) edited from the client, cuts
converted to each machine's HP-GL step; new RIP-queue style interface (toolbar, machines
sidebar, job table, inspector, dark theme by default); the interface and API are for the
desktop clients only, a browser sees a status page; Ubuntu 24.04 installation image with
three profiles (server + client, server + desktop, server only), published in two parts;
the client connects to a local server by itself.*

## [0.9.0] — 2026-10-24

### Ajouté
- **Prix de revient par travail** (encre + matière), sur la carte et dans le CSV ; prix
  saisis HT ou TTC, taux de TVA, affichage HT ou TTC au choix.
- Encres : contenance et prix de la cartouche → prix au litre (par défaut : cartouche
  Epson 700 ml à 123,90 € TTC, soit 177 €/l).
- **Catalogue de supports** : prix au m², ou largeur + longueur + prix payé du rouleau ;
  choisi à l'envoi ; matière comptée sur toute la laize (par défaut : HEXIS V3000WG,
  1,97 €/m², 1600 mm × 45 m).

*English: cost price per job (ink + media) on the card and in the CSV; ink price per
litre from cartridge size and price; media catalogue (price per m² or roll width, length
and price paid), chosen per job, media counted across the whole roll width; prices
entered and shown excl. or incl. VAT as chosen.*

## [0.8.0] — 2026-10-24

### Ajouté
- **Édition rapide** : échelle, rotation, miroir, marge, œillets, contour de découpe
  rectangulaire ; à l'envoi ou après coup (« Éditer », rendu refait depuis l'original).
- **Mise en file automatique** après le rendu (Epson, Kona), en attente ou suspendue ;
  enregistrée dans les réglages.
- **Largeur du média chargé** lue sur l'Epson par SNMP (Printer-MIB, RFC 3805) et reprise
  comme laize (`EKO_RIP_EPSON_SNMP`, `GET /api/machines/epson/media`) ; à valider sur la
  machine.
- **BAT** (`GET /api/travaux/{id}/bat.pdf?langue=fr|en`) : PDF A4 paysage, image en
  épreuve écran, découpe superposée, réglages, alertes, cadre « Bon pour accord ».
- **Aperçu de l'imposition** de la planche avant de la créer (`POST /api/planches/apercu`) :
  rouleau, éléments placés, longueur et surface utilisée.
- Choix de plusieurs fichiers à la fois ; visionneuse en grand avec dimensions en mm.
- **Pré-vérification** à l'envoi d'un PDF à imprimer : polices non incorporées, images
  de moins de 100 ppi à la taille imprimée (formulaires et images en ligne compris) ;
  alertes affichées sur la carte, sans bloquer le travail.
- **Ordre de découpe** : rainage, perforation et V-cut avant la coupe ; contours
  intérieurs avant ceux qui les contiennent ; à profondeur égale, le plus proche de la lame.
- **Planche : rotation de 90°** (option) quand elle raccourcit la planche ; un élément plus
  large que la laize passe tourné au lieu d'être refusé.
- **Mosaïque : numéro et traits d'assemblage** (option) dans une bande de 10 mm en pied
  de chaque lé.

*English: loaded media width read from the Epson over SNMP (Printer-MIB) and used as
roll width; proofs (BAT) as PDF; imposition preview before building a sheet; quick edit
(scale, rotation, mirror, margin, grommets, rectangular cut contour) on sending or on a
finished job; automatic queueing (on hold if wanted); several files at once; large
viewer; preflight (fonts not embedded, low-resolution images); cutting order; sheet
rotation; panel numbers and joining marks for tiles.*

## [0.7.0] — 2026-10-24

### Ajouté
- **File d'attente par machine** (Kona, Epson) : « Découper (Kona) » et « Imprimer
  (Epson) » mettent une page en file ; chaque machine passe une sortie à la fois, dans
  l'ordre ; en tête, monter, descendre, suspendre, reprendre, annuler ; historique avec
  « Refaire » (sans nouveau rendu) et « Retirer ». File gardée dans `file.json` ; une
  sortie coupée par un arrêt passe en échec au lieu de repartir au milieu.
- Epson, en attendant son pilote : les plaques à imprimer (jamais les tons de découpe)
  sont copiées dans `sorties/epson/`.
- **Blanc automatique** : plaque `White` générée après le rendu, en sous-couche sous
  l'encre (seuil réglable) ou en aplat, avec rétraction en mm ; union avec le blanc du
  fichier. Plaques lues et écrites en flux (bâches de plusieurs Go), TIFF LZW.
- **Encre et coût** : taux d'encre de chaque plaque (mesuré sur l'aperçu), surface,
  encre et coût estimés par page ; tarifs par encre (ml/m² à 100 %, €/l) et support
  (€/m²) dans Système (`tarifs.json`) ; export CSV de la consommation
  (`/api/rapports/consommation.csv`). Les tons de découpe ne comptent pas.
- **Nouvelle interface** : vues Travaux, File d'attente et Système ; panneau « Nouveau
  travail » avec zone de dépôt ; cartes avec vignette et badges d'état ; recherche et
  filtres ; vue file par machine ; affichage téléphone.

### Corrigé
- Un filet `CutContour` sans surimpression effaçait l'encre dessous (liseré non imprimé
  le long de la découpe). Les tons de découpe deviennent le colorant `None` dans le PDF
  imprimé : jamais imprimés, jamais de défonce. La découpe se lit toujours sur l'original.

### Modifié
- Les messages s'affichent dans un bandeau flottant, visible depuis toutes les vues.
- L'écran ne se reconstruit plus que si les données changent (un clic ne tombe plus sur
  un bouton remplacé).
- Guides d'utilisation FR/EN réécrits (file d'attente, nouvelle interface, glossaire) ;
  le pas HP-GL indiqué est corrigé (0,010 mm).
- Supprimer un travail efface aussi ses sorties en dossier ; refusé tant qu'une sortie
  l'attend dans la file.

### Retiré
- Route `POST /api/travaux/{id}/pages/{page}/decouper` : remplacée par `POST /api/file`.

*English: per-machine output queue (Kona, Epson; to top, up, down, hold, resume,
cancel, redo without re-rendering, history; Epson plates copied to `sorties/epson/`
until its driver exists), new interface (Jobs, Queue, System views, drop area, cards
with thumbnails and state badges, search and filters, phone layout), ink coverage and
cost estimate per page with editable rates and CSV export, automatic white (underlay or
flood, choke, union with the file's own white, streamed for multi-GB plates), cut spot
colours no longer knock out the ink beneath them (rendered as the PDF `None` colorant),
rewritten FR/EN usage guides.*

## [0.6.0] — 2026-10-24

### Ajouté
- **Contrôle d'accès** : comptes créés sur le serveur (`eko-rip-serveur utilisateur
  ajouter|supprimer|liste`), mots de passe hachés en Argon2id, session de 12 h par cookie
  `HttpOnly`, blocage 5 min après 5 essais faux. Écran de connexion et bouton « Se
  déconnecter ». Sans compte déclaré, l'accès reste libre et un bandeau rouge le signale.
- **Purge automatique** des travaux plus vieux que `EKO_RIP_CONSERVATION_JOURS` jours
  (30 par défaut, 0 = jamais), toutes les heures ; un travail en cours n'est jamais
  purgé. ⚠️ À la mise à jour, les travaux de plus de 30 jours sont effacés au démarrage.
- **Glisser-déposer** : un ou plusieurs fichiers lâchés sur la page partent avec les
  réglages du formulaire (écran web et client de bureau).
- Pied de page : version, espace libre du disque des données (en rouge sous 10 %),
  durée de conservation. Route `/api/systeme`.

### Modifié
- Les composites CMJN 32 bits et les TIFF d'aperçu sont effacés après le rendu (≈ 40 % de
  place en moins) ; les plaques de production restent, compressées en LZW.

*English: access control (server-side accounts `eko-rip-serveur utilisateur
ajouter|supprimer|liste`, Argon2id hashes, 12 h HttpOnly session, 5-minute lock after 5
wrong attempts, sign-in screen; open access with a red banner while no account exists),
automatic purge of old jobs, drag and drop, disk space in the footer, smaller job
folders.*

## [0.5.0] — 2026-10-24

### Ajouté
- **Mosaïque** : option à l'envoi ; une page plus large que la laize est coupée en lés de
  même largeur avec recouvrement réglable (20 mm par défaut), un lé par page ; l'original
  est gardé (`source-original.pdf`). La découpe de chaque lé est rognée à son bord.
- Les tracés de découpe sont rognés à la page : la lame ne part jamais hors du support.
- **Réglages enregistrés** : « Enregistrer ces réglages… » garde le formulaire sous un nom
  (mode, tracés, repérage, couleur, résolution, mosaïque) ; le choisir remplit le
  formulaire.
- **Dossiers surveillés** : chaque réglage a son dossier `<données>/entrees/<nom>/` ; un
  fichier déposé (PDF, AI, SVG), une fois sa copie terminée, devient un travail avec ce
  réglage ; un fichier refusé part dans `refuses/` avec la raison.

*English: tiling (panels of equal width with overlap when the page is wider than the
roll, cut clipped per panel), cut paths clipped to the page, saved presets and hot
folders (`entrees/<preset>/`, rejected files moved to `refuses/` with the reason).*

## [0.4.0] — 2026-10-24

### Ajouté
- **Gestion des couleurs** : profils ICC déposés depuis l'écran (en-tête vérifié, rangés
  dans `<données>/profils/`, jamais livrés avec le logiciel) ; par travail, profil
  d'entrée CMJN (par exemple Epson Wide Gamut), profil d'entrée RVB, profil du support
  en sortie, intention de rendu, option « ignorer les profils du PDF ». L'aperçu
  composite simule le support (épreuve écran). Les tons directs ne sont pas convertis.
- **Imbrication (planche)** : cocher des pages de travaux et leur nombre de copies, choisir
  la laize et l'espacement, puis « Créer la planche » ; les éléments sont placés en rangées
  sur la laize, et la planche devient un travail ordinaire (rendu, repérage, découpe de tous
  ses contours). Un élément plus large que la laize est refusé avec sa largeur.
- Le CI vérifie la syntaxe JavaScript des pages.
- Les plaques de découpe (`CutContour`…) sont signalées « découpe, non imprimée » ; la
  liste par page (`plaques_decoupe`) servira au pilote d'impression pour les exclure.

*English: colour management (ICC profiles uploaded from the screen, CMYK/RGB input,
media output, rendering intent, soft-proof preview), cut plates flagged as not printed,
nesting (several jobs and copies on the roll width as one sheet).*

## [0.3.0] — 2026-10-24

### Ajouté
- **Découpe seule** : un fichier AI (enregistré « compatible PDF »), PDF ou SVG est
  découpé sans être imprimé. Choix des tracés : tons de découpe (`CutContour`…, ou en
  SVG le nom du calque ou du tracé) ou tous les tracés. Un SVG ne peut être que découpé.
- **Envoi au plotter** depuis l'écran (« Envoyer au plotter »), avec son état. Le Mutoh
  Kona, branché en USB, est reconnu par Linux comme un port série (puce FTDI) : le
  paquet installe une règle udev qui le présente en `/dev/kona` ; réglages du port
  dans `/etc/default/eko-rip-serveur`.
- Aperçu des tracés à découper dans la fiche du travail.
- **Repérage Kona à l'impression** : croix P1–P4 (repérage manuel) ou cadre Mutoh de
  type 1 (lecture automatique, sans code-barres ni CutServer), aux cotes du manuel
  Kona ; la page est agrandie, l'image décalée, les repères en noir pur, et les tracés
  de découpe suivent le même décalage.

- **PDF multipages** : chaque page est rendue avec ses propres plaques (une page sans ton
  direct n'a pas sa plaque), reçoit ses repères, et a son fichier de découpe et son
  envoi au plotter. API par page : `/api/travaux/{id}/pages/{n}/…`.
- **Supprimer** un travail terminé ou en échec, **relancer** un travail en échec (les
  sorties précédentes sont effacées avant le nouveau rendu).

### Modifié
- **HP-GL au pas de 0,010 mm** (100 unités par mm) au lieu de 0,025 mm : c'est le seul
  pas accepté par la découpe de contour du Kona. Régler le menu « Resolution » du Kona
  sur 0,010 mm.

*English: cut-only mode (AI, PDF, SVG; cut spot colours or all paths), send to the
Mutoh Kona from the screen (USB FTDI serial port, udev rule, /dev/kona), Kona
registration at print time (P1–P4 crosses or Mutoh type 1 frame), multi-page PDFs,
delete/retry jobs, HP-GL at 0.010 mm per step.*

## [0.2.0] — 2026-10-23

### Ajouté
- **Image d'installation du serveur** (`eko-rip-center-serveur-<version>-amd64.iso`) :
  l'installateur officiel Debian 13 avec une entrée « Installer E-KO RIP - EFFACE LE
  DISQUE » en tête des menus (démarrage BIOS et UEFI). L'installation est automatique :
  français, nom `eko-rip`, disque entier, SSH, serveur E-KO RIP Center installé et
  démarré. Seuls le mot de passe du compte `eko` et la confirmation d'écriture du
  disque sont demandés ; l'adresse de l'écran s'affiche à la connexion de la console.
- **Découpe** : les tracés peints dans un ton de découpe (`CutContour`, `Thrucut`,
  `Kisscut`, `Insidecut`, `Perforation`, `Creasing`, `Score`, `Vcut` ; casse et espaces
  ignorés) sont extraits du PDF, formulaires et transformations compris, puis écrits en
  HP-GL (1/40 mm, un outil par type de ton). Le fichier `.plt` se télécharge depuis
  l'écran. Éprouvé sur une planche de 48 stickers réelle.

### Corrigé
- La release ne joint plus le journal de construction de l'image Docker.
- Le paquet Debian du serveur a une description.

*English: cut paths (CutContour, Thrucut, Kisscut…) extracted from the PDF and written
as HP-GL, downloadable from the screen; server installation image (Debian 13 installer with an automatic
“E-KO RIP” entry, BIOS and UEFI; only the account password and the disk write
confirmation are asked; wipes the disk). Release no longer attaches the Docker build
record.*

## [0.1.0] — 2026-10-23

Première version : la chaîne PDF → plaques d'encre fonctionne, sans pilote de machine.

### Ajouté
- **Serveur** : reçoit un PDF depuis le navigateur (contrôle de l'en-tête, de la
  taille et de la résolution), le rend avec Ghostscript en plaques 8 bits :
  CMJN plus une plaque par ton direct. Le blanc (`White`) et l'argent métallisé
  (`Silver`) sortent sur leur propre plaque.
- **Écran web** : envoi, liste des travaux, aperçu composite et aperçu de chaque
  plaque ; français et anglais.
- **Client de bureau** (macOS, Windows, Linux) : retient l'adresse du serveur et
  ouvre son écran ; menu « Changer de serveur ».
- **Paquets** : image Docker, paquet Debian avec service systemd, binaire Linux.

### Limites connues
- Aucun pilote d'imprimante ni de plotter : les plaques ne partent pas encore vers
  les machines.
- Première page seulement d'un PDF multipage (corrigé après la 0.2.0).
- Pas d'authentification : le serveur ne doit être joignable que depuis le réseau
  de l'atelier.
- Paquets du client non signés : macOS et Windows afficheront un avertissement.

*English: first release. PDF to ink plates (CMYK + one plate per spot colour, White
and Silver included), web screen in French and English, desktop client, Docker image,
Debian package. No printer or cutter driver yet.*
