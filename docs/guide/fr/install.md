---
title: Installer Kalamu
lede: "Installez l’application sous Windows, macOS ou Linux, puis choisissez qui fera la lecture : un modèle sur votre ordinateur ou un fournisseur en ligne."
description: Installer Kalamu sous Windows 11, macOS ou Linux, puis télécharger un modèle hors ligne ou ajouter une clé d’API de Google, OpenAI, Anthropic ou Mistral.
---

[English](../install.md)

## Installer Kalamu

**Windows.** Installez Kalamu depuis le
[Microsoft Store](https://apps.microsoft.com/detail/9MXT5555BZ1H), qui le signe et le tient à
jour. Depuis un terminal, `winget install 9MXT5555BZ1H -s msstore` installe la même copie.

Si votre ordinateur ne peut pas utiliser le Store, téléchargez le programme d’installation sur la
[page des versions](https://github.com/fmadore/Kalamu/releases) :
`Kalamu_<version>_x64-setup.exe` pour les PC Intel et AMD, `Kalamu_<version>_arm64-setup.exe`
pour les portables Snapdragon. Ces deux fichiers ne sont pas encore signés. Vérifiez donc d’abord
le fichier comme l’expliquent les notes de la version, sous *Checking a download* (en
anglais) : son empreinte SHA-256 doit correspondre à sa ligne dans `SHA256SUMS`. La
première fois, Windows SmartScreen affiche ensuite un avertissement. Choisissez **Informations
complémentaires**, puis **Exécuter quand même**.

**macOS.** Téléchargez `Kalamu_<version>_aarch64.dmg` sur la
[page des versions](https://github.com/fmadore/Kalamu/releases), ouvrez-le et faites glisser
Kalamu dans le dossier Applications. L’application est signée et vérifiée par Apple : macOS
l’ouvre après sa question habituelle sur les applications téléchargées sur internet.

Avec [Homebrew](https://brew.sh), une seule commande installe la même image disque et place
`kalamu-cli` dans votre `PATH` ; `brew upgrade` suit ensuite chaque version :

```sh
brew install --cask fmadore/tap/kalamu
```

**Linux.** Sous Ubuntu 24.04 ou plus récent, Debian 13 ou un système qui en dérive, téléchargez
`Kalamu_<version>_amd64.deb` sur la [page des versions](https://github.com/fmadore/Kalamu/releases),
vérifiez-le avec `SHA256SUMS`, puis installez-le avec
`sudo apt install ./Kalamu_<version>_amd64.deb` (ou en l’ouvrant dans votre logithèque). Sur une
autre distribution assez récente (une bibliothèque C en version 2.39 ou plus, comme Fedora 41),
téléchargez `Kalamu_<version>_amd64.AppImage`, rendez-le exécutable et ouvrez-le. Kalamu ne tourne
que sur les ordinateurs x86-64. Son icône apparaît dans la zone de notification là où le bureau en
affiche une ; sous GNOME, l’extension AppIndicator d’Ubuntu la fournit. Fermer la fenêtre quitte
Kalamu, après vous avoir demandé s’il faut poursuivre un traitement en cours.

## Le premier lancement

À sa première ouverture, sans clé enregistrée ni rien d’installé sur l’ordinateur, Kalamu
s’ouvre sur **Paramètres**, avec **Bienvenue dans Kalamu**. Choisissez **Enregistrement**,
**Scan ou photo**, **Texte existant** ou **Lien YouTube** pour connaître la destination
de vos données et le coût du traitement. Consulter ces choix ne déclenche aucun envoi
ni téléchargement. Un lien YouTube public nécessite un service en ligne. Lorsque vous
ajoutez le lien dans **Nouveau traitement**, Kalamu demande le titre à YouTube.
Google facture la durée de la vidéo lors du traitement.

**Aller directement aux paramètres** permet de passer cette étape. **Afficher les choix
de départ** vous y ramène tant que vous n’avez ni clé ni modèle installé. Pour les
fichiers sur votre ordinateur, vous avez deux possibilités.

- **Utiliser un modèle sur cet ordinateur** : gratuit, sans compte, et rien ne quitte votre
  ordinateur. Le modèle est téléchargé une fois ; il est plus lent qu’un modèle en ligne. Voir
  [Travailler hors ligne](offline.md).
- **Ajouter la clé d’un service en ligne** : plus rapide et souvent plus juste. Vous ouvrez un
  compte chez le fournisseur, qui facture ce que vous utilisez, et vos fichiers lui sont
  envoyés. Voir ci-dessous.

Dès que l’un ou l’autre est en place, Kalamu ne s’ouvre plus sur Paramètres. **Lire le guide**,
dans l’écran d’accueil, le **Glossaire** et **Paramètres › À propos**, ouvre ce guide dans la
langue de l’interface.

## Ajouter une clé d’API

1. Ouvrez **Paramètres** (<kbd>Ctrl</kbd> <kbd>,</kbd> sous Windows et Linux, <kbd>⌘</kbd>
   <kbd>,</kbd> sur un Mac), puis **Clés d’API**.
2. À côté du fournisseur choisi, **Obtenir une clé** ouvre la page du fournisseur, où vous créez
   la clé. Copiez-la. (La version du Mac App Store n’affiche pas ce bouton : ouvrez le site du
   fournisseur dans votre navigateur pour créer et copier la clé.)
3. Collez la clé et cliquez sur **Enregistrer**. Kalamu la teste et indique le nombre de
   modèles accessibles. Pour une clé enregistrée, **Tester** interroge de nouveau le
   fournisseur sans envoyer vos documents. **Modifier** permet de saisir une nouvelle clé.
   **Annuler** conserve la clé enregistrée.

La clé est gardée dans le Gestionnaire d’identification de Windows, dans le Trousseau de macOS
ou, sous Linux, dans le trousseau de votre bureau (GNOME Keyring ou KWallet, par le Secret
Service), jamais dans un fichier de Kalamu, et elle n’est envoyée qu’à son fournisseur. Sous Linux,
un trousseau doit être ouvert : s’il n’y en a aucun, comme après une connexion sans mot de passe,
Kalamu le signale et n’enregistre rien tant que vous n’en avez pas créé ou déverrouillé un. Vos fichiers
vont directement de votre ordinateur à ce fournisseur. Ils ne passent jamais par un serveur de
Kalamu, car il n’y en a pas.

**Retirer**, à côté d’une clé enregistrée, demande d’abord confirmation : la clé est supprimée du
Gestionnaire d’identification de Windows, du Trousseau de macOS ou du trousseau de votre bureau,
et pour utiliser de nouveau ce
fournisseur, il faudra coller une clé. **Annuler** la garde.

> **Quel fournisseur choisir ?** Tous lisent bien l’imprimé et l’écriture manuscrite. Si vous
> n’avez pas de préférence, commencez par celui avec lequel votre établissement a déjà un accord,
> ou par Gemini, dont les petits modèles coûtent assez peu pour faire des essais sans compter.
> Vous pouvez ajouter plusieurs clés et [comparer des modèles](review.md#comparer-des-modeles)
> sur vos propres documents : vous en apprendrez plus qu’avec n’importe quel classement.
