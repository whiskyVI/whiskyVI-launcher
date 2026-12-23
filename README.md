# whiskyVI

**Lanceur de jeux pour Linux et Windows x64** · Rust et Slint · Version candidate **0.3.2-rc.2**

Choisissez une application locale, vérifiez les fichiers et suivez la mémoire vidéo pendant la session. whiskyVI reprend la langue de votre système à chaque ouverture. Il propose l’anglais, le portugais, le français, l’allemand, l’espagnol et l’italien. En l’absence d’une langue prise en charge, il utilise l’anglais.

[Guia em português](docs/GUIA.pt.md) · [Notes de version](docs/RELEASE.fr.md) · [Historique](CHANGELOG.md) · [Licences](NOTICE.md)

## Premier lancement

| Système | Sélection | Effet des réglages |
| --- | --- | --- |
| Linux x64 · direct | Fichier ELF x64 exécutable de confiance | L’application conserve ses propres réglages. |
| Linux x64 · Gamescope | Même fichier et [Gamescope](https://github.com/ValveSoftware/gamescope) installé séparément | Résolution du jeu, résolution de sortie, limite de FPS et filtre linéaire, FSR 1 ou NIS. |
| Windows x64 | Installation VODKA avec D3D12 et dossier de jeu autorisé | Le lanceur demande une résolution, une limite de FPS et, en option, DLSS, FSR ou XeSS. Les composants et le matériel doivent être compatibles. |

1. Extrayez l’archive de votre système et ouvrez **whiskyVI** ou **whiskyVI.exe**.
2. Cliquez sur **Parcourir**. Sous Windows, indiquez également le chemin de **vodka.exe**. Utilisez uniquement des programmes et des fichiers de confiance.
3. Choisissez vos réglages puis **Enregistrer**. Sous Linux, choisir un profil active Gamescope. Décochez **Utiliser Gamescope** pour lancer directement.
4. **Vérifier** contrôle les fichiers sans exécuter le programme sélectionné. **Lancer** répète ce contrôle avant le démarrage.

| Profil | Résolution du jeu | Limite demandée |
| --- | --- | --- |
| Économie | 1280 × 720 | 30 FPS |
| Portable | 1280 × 720 | 60 FPS |
| Équilibré | 1664 × 936 | 60 FPS |

Sous Linux, la sortie des profils est de 1920 × 1080. Pour FSR ou NIS, choisissez une résolution de sortie supérieure à celle du jeu. L’option par défaut de Windows laisse le moteur gérer la mise à l’échelle interne.

## Limites

whiskyVI ne contient aucun jeu, moteur de compatibilité, pilote ou composant graphique propriétaire. La version Linux ouvre des programmes Linux natifs. Elle ne convertit aucun fichier Windows ou console. La prise en charge d’un jeu par un moteur externe doit être vérifiée séparément. Le projet est indépendant.

Le suivi NVIDIA nécessite un pilote avec **nvidia-smi**. Les relevés espacés d’environ deux secondes incluent les autres applications. Lorsque plusieurs cartes répondent, whiskyVI suit celle qui déclare le plus de mémoire. Un profil ne garantit ni FPS, ni plafond de VRAM. Les tests automatisés ne mesurent pas les performances en jeu.

## Vie privée

Les journaux restent locaux. Les diagnostics de session peuvent contenir des chemins privés. **Exporter le profil** enregistre uniquement les paramètres graphiques et la plateforme. Pour désactiver le lien de soutien, effacez le champ Ko-fi dans les réglages puis enregistrez. Le navigateur ne s’ouvre que sur demande.

## Compilation et tests

Utilisez Rust stable, les outils de compilation C/C++ et Python 3.11 ou plus récent. Sous Windows, utilisez MSVC x64 et le Windows SDK. Les paquets de développement Ubuntu figurent dans le [workflow manuel](.github/workflows/build.yml).

~~~sh
python3 -m unittest discover -s tests -v
cargo test --release --locked
cargo build --release --locked
./target/release/whiskyvi-launcher --preview preview fr-CH
python3 tools/preview.py preview
~~~

Sous Windows, utilisez la commande PowerShell du [guide](docs/GUIA.pt.md). Le mode de prévisualisation génère les deux interfaces sans démarrer de jeu. Utilisez un nouveau dossier à chaque essai.

**GitHub Actions → Build whiskyVI → Run workflow** produit les exécutables, le code du lanceur, les sources des dépendances compilées et les empreintes SHA-256. Le workflow ne publie aucune version. Les archives de sources accompagnent les exécutables lors de la diffusion.

Le code du lanceur est sous [GNU GPL version 3 ou ultérieure](LICENSE). Les dépendances conservent leurs propres licences.
