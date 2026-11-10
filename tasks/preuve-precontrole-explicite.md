# Point 6 — Précontrôle explicite, 26/10/2026

Base : 4362bc2 ; branche codex/rip-precontrole-explicite.

## Résultat

Le précontrôle produit désormais une alerte globale `precontrole_impossible` lorsque le PDF est illisible, sans pages ou lorsque la tâche échoue. Une inspection de page interrompue produit `precontrole_incomplet`, conserve les alertes déjà trouvées et poursuit les pages suivantes. Les alertes restent non bloquantes, sont conservées dans job.json et affichées en français et en anglais. Les journaux portent le travail, la page et une cause stable.

La lecture des contenus et des ressources détecte les références absentes, filtres invalides, contenus malformés, matrices invalides et profondeur excessive des formulaires. Les ressources héritées directes et indirectes restent prises en charge ; une page blanche sans Contents reste valide. Ce contrôle ciblé des polices et résolutions d’images ne constitue pas un validateur PDF exhaustif.

## Vérification

- Suite serveur complète : **268 réussites, 0 échec, 2 ignorés** (benchmark manuel et capture Epson externe inchangés).
- Neuf tests ciblés de précontrôle ; test d’import réel vérifiant l’alerte retournée et persistée, y compris une panique injectée temporairement dans la tâche.
- Sept mutations détectées : PDF illisible masqué, décodage permissif, repli sur flux brut, profondeur masquée, alerte partielle supprimée, alertes connues perdues et échec de tâche masqué au véritable point d’appel. Sources restaurées après chaque contre-épreuve.
- Clippy tous targets avec `-D warnings`, syntaxe JavaScript, doublons de traduction et `git diff --check` : conformes.
- Relecture indépendante favorable après correction et tests des ressources héritées.
- Serveur local temporaire sur 127.0.0.1:8667 : import du PDF illisible accepté, alerte persistée et affichage FR/EN vérifié. Le rendu du PDF invalide échoue ensuite normalement. Serveur arrêté et onglet fermé.

Capture FR : /Users/mathieuvignaud/.codex/visualizations/2026/10/26/01a1792e-d2b1-7eb1-a85b-8d1492a13a8e/precontrole-fr.png

Les preuves de commande et de mutation sont dans /private/tmp/eko-rip-lot6-*.log ; elles sont temporaires. Aucun équipement d’atelier contacté, aucune fusion, publication, release ou modification de version.
