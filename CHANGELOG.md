# Modifications

## 0.3.2-rc.2 · 22 décembre 2026

- L’interface, les messages et les sélecteurs de fichiers suivent les préférences linguistiques du système.
- Lancement direct de programmes Linux x64 et profils Gamescope facultatifs. Retrait de l’ancien moteur Linux, du mode WSL et de ses réglages de mémoire.
- Les vérifications ne démarrent aucun des programmes sélectionnés. Les journaux de VRAM et le comparateur couvrent les deux systèmes.
- Quatorze avis complémentaires reliés au verrou Cargo. Les sources compilées sont archivées et vérifiées à chaque compilation.

## 0.3.2-rc.1 · 22 décembre 2026

- Le lanceur dispose désormais de son propre dépôt. Les moteurs se choisissent dans une installation existante.
- Le dossier du jeu est vierge à la première ouverture. Les profils exportés et les aperçus de contrôle omettent les chemins personnels et l’identifiant de la carte.
- Le fichier de réglages existant reste lisible. Changer de profil préserve le chemin du moteur Linux.
- En présence de plusieurs cartes NVIDIA, le choix automatique privilégie la plus grande capacité mémoire déclarée. La capacité ne prédit pas les performances.
- Les sessions D3D12 reçoivent le marqueur `n/a` pour la politique de mémoire Linux. Le comparateur écarte aussi les anciens profils Windows et les relevés désordonnés.
- Le workflow manuel vérifie les deux plateformes et crée des archives de test séparées. Le dépôt exclut les binaires, les données de jeu, les profils privés et les journaux.

## 0.3.1-wvi.1 · Base du projet

Lanceur à trois profils, sélection de l’upscaling, vérification des fichiers, modes Linux, Windows et WSL 2, suivi local de la VRAM et bouton Ko-fi configurable. Les distributions personnelles contenaient également un moteur Linux distinct.
