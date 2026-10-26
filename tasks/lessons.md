# Lecons du lot 4

Consignes existantes consultees : ~/.claude/CLAUDE.md et /Users/mathieuvignaud/Documents/ClaudeCode/tasks/lessons.md (notamment RIP 23-25/10), plus le plan todo-rip-multiplateforme.md. Les documents communs ne sont pas modifies.

[2026-10-26] | Une boucle multipage appelait une fonction unitaire qui reparsait tout le PDF a chaque page, y compris une analyse supplementaire pour detecter la fin. | Analyser le document une fois par extraction groupee ; conserver les erreurs par page et la politique de chaque appelant (prefixe lisible, refus global ou position vide). Comparer les memes octets et resultats, alterner les mesures et limiter le gain annonce a ce qui est mesure. La preuve thread doit verifier le vrai chemin async, pas seulement la presence du mot spawn_blocking.
