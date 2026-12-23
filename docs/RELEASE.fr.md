# whiskyVI 0.3.2-rc.2

Version candidate du lanceur pour Linux et Windows x64.

- L’interface suit la langue du système à chaque démarrage. Six langues sont disponibles, avec repli sur l’anglais.
- Sous Linux, le lancement direct ouvre un programme ELF x64 local. Gamescope est facultatif pour les trois profils graphiques, FSR 1 et NIS.
- Sous Windows, indiquez une installation VODKA séparée. Les options DLSS, FSR et XeSS dépendent du moteur, du matériel et des composants disponibles.
- Le suivi local de la VRAM permet de comparer deux sessions sur la même machine. Les profils exportés ne contiennent aucun chemin personnel.
- Les exécutables sont accompagnés des avis de licence, des sources du lanceur et des archives des dépendances compilées.

## Mise à jour

Les anciens réglages de moteur Linux sont ignorés. Sélectionnez à nouveau un programme Linux natif. Le lancement via WSL a été retiré. Pour comparer des sessions, utilisez deux relevés de cette nouvelle version.

## Télécharger et tester

Choisissez l’archive Linux-x64.tar.gz ou Windows-x64.zip. Vérifiez son empreinte à l’aide de SHA256SUMS puis extrayez le dossier complet. Lancez whiskyVI et utilisez **Vérifier** avant **Lancer**. Les archives GitHub et sources contiennent le code.

Les contrôles automatisés valident les fichiers, les profils et le rendu des interfaces. Aucun jeu, moteur ou pilote propriétaire n’est fourni. Les performances en jeu et la compatibilité avec une version précise de VODKA restent à confirmer.
