# Fiabilisation ERP / RIP - lot 4, 26/10/2026

Base RIP : ce2459b (0.26.0). Branche codex/rip-geometries-pdf.
Lots ERP 1 a 3 valides separement, aucun merge/deploiement dans cette session.

- [x] Lire consignes Claude, plan et lecons RIP communs ; examiner appels via Graphify et code.
- [x] Mesurer la boucle actuelle sur un PDF multipage reproductible, a resultat identique.
- [x] Extraire les tailles de toutes les pages avec une seule analyse du document ; preserver les erreurs par page.
- [x] Remplacer les boucles de geometrie et deplacer le calcul de surface dans spawn_blocking.
- [x] Tester geometries, arret sur page invalide, alertes Kona et rotation ; contre-epreuves et A/B.
- [x] Cargo test serveur, clippy, relecture independante et preuve ecrite.
- [ ] Validation avant lot 5 ; aucune fusion, version, release ou intervention atelier sans cette etape.
