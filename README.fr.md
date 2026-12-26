<p align="center"><img src="assets/winy.svg" alt="Winy" width="96"></p>

<h1 align="center">Winy</h1>

<p align="center"><b>Un Windows plus léger et plus privé.</b></p>

<p align="center"><a href="https://github.com/n0z0/winy/releases/latest"><b>Télécharger</b></a> · <a href="https://n0z0.if.co.id/winy/">Site web</a></p>

<p align="center"><a href="README.md">English</a> · <a href="README.ru.md">Русский</a> · <a href="README.uk.md">Українська</a> · <a href="README.ja.md">日本語</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.zh.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文（台灣）</a> · <a href="README.ko.md">한국어</a> · <b>Français</b> · <a href="README.tr.md">Türkçe</a></p>

Winy remplace la barre des tâches, la recherche de fichiers, l’Explorateur et le Gestionnaire des tâches par de petits programmes rapides, et coupe les données que Windows envoie à Microsoft. Gratuit, pour Windows 10 et 11 (x64).

<p align="center"><img src="docs/screenshots/taskbar.webp" alt="Winy" width="100%"></p>

## À lire d’abord

- Winy modifie des parties importantes de Windows. Créez d’abord un point de restauration ou essayez-le sur un autre PC.
- Le programme n’est pas encore signé : SmartScreen ou votre antivirus peut vous avertir. Téléchargez-le uniquement depuis cette page.
- **La suppression d’applications** efface définitivement les applications fournies avec Windows. C’est irréversible.

## Installer

Ouvrez PowerShell, collez cette ligne et appuyez sur Entrée. Choisissez **Oui** quand Windows demande l’autorisation.

```powershell
irm https://n0z0.if.co.id/winy/install.ps1 | iex
```

La commande vérifie le téléchargement, coupe la télémétrie et ouvre Winy. Sans PowerShell : téléchargez `Winy.exe` depuis la [dernière version](https://github.com/n0z0/winy/releases/latest) et exécutez-le en tant qu’administrateur.

Un doute ? Choisissez l’essai de 15 minutes sans installation.

## Que choisir

Ne cochez pas tout d’un coup. Vous pourrez en ajouter plus tard en rouvrant Winy.

| Choix | Composants |
|---|---|
| **Commencez par** | Analyse du disque, visionneuse de photos et Paramètres. Ils ne remplacent rien dans Windows ; seul Win+I ouvre les Paramètres de Winy. |
| **Facultatif** | Barre des tâches, Gestionnaire des tâches, recherche et gestionnaire de fichiers. En les retirant, ceux de Windows reviennent. Winy Drop échange des fichiers avec votre téléphone, équipé de l’application gratuite LocalSend. |
| **Utilisateurs avancés** | Remplacer l’Explorateur comme bureau. |
| **À éviter** | La suppression d’applications, sauf si vous êtes sûr. |

## Mettre à jour

Winy cherche les mises à jour toutes les heures et les installe tout seul. Une petite fenêtre indique quand la mise à jour est en cours puis terminée. Pour voir la version, faites un clic droit sur une zone vide de la barre de Winy.

## Désinstaller

- Ouvrez Winy et choisissez **Désinstaller Winy**, ou allez dans **Paramètres → Applications → Applications installées → Winy → Désinstaller**. Les anciens réglages de Windows reviennent ; les applications supprimées, non.
- Plus de barre des tâches ni de bureau ? Ctrl+Alt+Suppr → **Gestionnaire des tâches** → **Exécuter une nouvelle tâche**, tapez `explorer.exe`, puis supprimez Winy.

## Confidentialité

Winy n’a pas de télémétrie. Les cas où il utilise le réseau sont décrits dans les [notes de confidentialité](CODE_SIGNING.md#privacy). Windows Update, Defender et SmartScreen restent actifs, car ils protègent votre PC.

## Aide

Un problème ? [Ouvrez une issue](https://github.com/n0z0/winy/issues/new) en indiquant votre version de Windows et ce que vous avez installé.

Développeurs : voir [DEV.md](DEV.md).

## Licence

[MIT](LICENSE-MIT) ou [Apache-2.0](LICENSE-APACHE). Basé sur le travail de [Lemxy et des contributeurs](CONTRIBUTORS.md).

L’utilisation de ce projet par Anthropic pour entraîner une IA est refusée : [déclaration](ANTHROPIC-AI-TRAINING-REFUSAL.md).
