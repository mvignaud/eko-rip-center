# Lecons du lot 4

Consignes existantes consultees : ~/.claude/CLAUDE.md et /Users/mathieuvignaud/Documents/ClaudeCode/tasks/lessons.md (notamment RIP 23-25/10), plus le plan todo-rip-multiplateforme.md. Les documents communs ne sont pas modifies.

[2026-10-26] | Une boucle multipage appelait une fonction unitaire qui reparsait tout le PDF a chaque page, y compris une analyse supplementaire pour detecter la fin. | Analyser le document une fois par extraction groupee ; conserver les erreurs par page et la politique de chaque appelant (prefixe lisible, refus global ou position vide). Comparer les memes octets et resultats, alterner les mesures et limiter le gain annonce a ce qui est mesure. La preuve thread doit verifier le vrai chemin async, pas seulement la presence du mot spawn_blocking.

[2026-10-26] | Des preparations paralleles lisaient plusieurs fois le meme gros PDF ; annuler une future spawn_blocking ne stoppe pas son thread. | Partager le tampon, acquérir la place avant tout gros traitement et transporter la garde dans le thread, copies comprises. Verifier annulation et reprise par tests, pas seulement le chemin heureux. Lire la version exacte des bibliotheques : Tokio 1.54 deplace deja un Vec dans fs::write ; une reference au nouveau tampon partage aurait, elle, besoin d’une copie. Un semaphore de concurrence ne constitue pas un plafond RAM en octets.
