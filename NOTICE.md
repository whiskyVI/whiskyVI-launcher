# Origine et licences

## Lanceur

Le lanceur Rust et Slint et le comparateur Python sont issus des sources whiskyVI 0.3.1-wvi.1 du 22 décembre 2026. Les modifications sont datées dans [CHANGELOG.md](CHANGELOG.md). Le code de whiskyVI conserve la licence [GPL-3.0-or-later](LICENSE). Pour cette distribution, l’option GPL-3.0-only de Slint est utilisée avec la GPL version 3 du lanceur.

La version 0.3.2-rc.2 lance directement un programme Linux x64. Les moteurs des anciennes distributions personnelles et leurs modifications ne sont ni intégrés ni nécessaires. Sous Linux, Gamescope est facultatif. Sous Windows, VODKA s’installe séparément. L’interface de commande Windows a pour référence la révision e71f45ab581e2a6e4562e3dd4413ee72a29add5b. Ces projets sont indépendants et conservent leurs propres licences.

## Inventaire vérifiable

Cargo.lock fixe les versions et les empreintes des paquets téléchargés. Les archives binaires contiennent les avis des paquets résolus dans licences/ et l’inventaire licences/dependencies.json. Le champ compiled distingue les paquets effectivement compilés, outils de compilation compris. La présence dans l’inventaire ne signifie pas nécessairement que le composant est lié au programme.

Quatorze versions n’incluaient pas de texte de licence à la racine du paquet Cargo. Le [registre des avis complémentaires](licences/upstream.json) associe à chaque version l’empreinte du paquet, la révision déclarée, les liens des avis et leurs empreintes SHA-256. Les textes sont conservés tels quels. Les fichiers identiques sont mutualisés.

| Paquets | Avis récupérés |
| --- | --- |
| clipboard-win | Boost Software License 1.0 |
| drm-fourcc, rspolib, skia-bindings, skia-safe, taffy | MIT |
| gl_generator, khronos_api, spirv | Apache 2.0 |
| lyon_algorithms, lyon_extra, lyon_geom, lyon_path, profiling | MIT ou Apache 2.0, avec les deux avis des projets |

Pour drm-fourcc 2.2.0, le manifeste indique MIT. Le texte a été ajouté par le projet dans la révision bb1b81f184650e1418e1dce512e34071675206d7, après la révision du paquet. Les contributeurs cités dans le README de cette dernière sont Daniel Franklin et Victor Brekenfeld. Pour skia-bindings, Cargo signale un arbre de travail modifié à la création du paquet. L’avis provient de la révision de base. Seule l’empreinte du paquet publié identifie ses sources exactes.

## Sources de la distribution

Le ZIP GitHub inclus contient le code du lanceur et ses scripts. Dans la même version, les archives Linux-sources.zip et Windows-sources.zip, préfixées par le nom et la version, contiennent les paquets Cargo originaux utilisés pour chaque compilation. Leurs empreintes sont vérifiées contre Cargo.lock. Les instructions de compilation figurent dans README.md. Les outils système et les programmes externes restent séparés.

La création d’une archive échoue si un complément est modifié, si un avis manque ou si les sources compilées ne correspondent pas au verrou Cargo. L’inventaire est un contrôle technique des fichiers.
