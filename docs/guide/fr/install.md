---
title: Installer Kalamu
lede: "Installez l’application sous Windows, macOS ou Linux, puis choisissez qui fera la lecture : un modèle sur votre ordinateur ou un fournisseur en ligne."
description: Installer Kalamu sous Windows 11, macOS ou Linux, puis télécharger un modèle hors ligne ou ajouter une clé d’API de Google, OpenAI, Anthropic ou Mistral.
---

[English](../install.md)

## Windows

Installez Kalamu depuis le [Microsoft Store](https://apps.microsoft.com/detail/9MXT5555BZ1H), qui le signe et le tient à jour. Depuis un terminal, ceci installe la même copie :

```sh
winget install 9MXT5555BZ1H -s msstore
```

Si votre ordinateur ne peut pas utiliser le Store, prenez le programme d’installation sur la [page des versions](https://github.com/fmadore/Kalamu/releases) : `Kalamu_<version>_x64-setup.exe` pour les PC Intel et AMD,
`Kalamu_<version>_arm64-setup.exe` pour les portables Snapdragon. Ces deux fichiers ne sont pas encore signés :

1. Vérifiez d’abord le fichier, comme l’expliquent les notes de la version sous *Checking a download* (en anglais). Son empreinte SHA-256 doit correspondre à sa ligne dans `SHA256SUMS`.
2. Windows SmartScreen affiche un avertissement la première fois. Choisissez **Informations complémentaires**, puis **Exécuter quand même**.

## macOS

Téléchargez `Kalamu_<version>_aarch64.dmg` sur la [page des versions](https://github.com/fmadore/Kalamu/releases), ouvrez-le et faites glisser Kalamu dans le dossier Applications. Apple l’a vérifié et notarié : macOS l’ouvre après sa question
habituelle sur les applications téléchargées sur internet.

Avec [Homebrew](https://brew.sh), une seule commande installe la même application et place `kalamu-cli` dans votre `PATH`. Ensuite, `brew upgrade` suit chaque version :

```sh
brew install --cask fmadore/tap/kalamu
```

## Linux

Kalamu fonctionne sur les ordinateurs x86-64. Prenez le fichier de votre système sur la [page des versions](https://github.com/fmadore/Kalamu/releases) et vérifiez-le avec `SHA256SUMS`.

- **Ubuntu 24.04 ou plus récent, Debian 13, ou un système qui en dérive** : `Kalamu_<version>_amd64.deb`. Ouvrez-le dans votre logithèque, ou tapez ceci dans un terminal ouvert dans le dossier où il se trouve :

  ```sh
  sudo apt install ./Kalamu_*_amd64.deb
  ```

- **Une autre distribution récente**, comme Fedora 41 : `Kalamu_<version>_amd64.AppImage`. Rendez-le exécutable et ouvrez-le. Il demande une bibliothèque C en version 2.39 ou plus.

Sous GNOME, l’extension AppIndicator d’Ubuntu affiche l’icône de Kalamu dans la barre du haut.

## Mettre Kalamu à jour

Le Microsoft Store met Kalamu à jour tout seul. Toute autre copie vous dit quand une version est disponible, au bas de la barre latérale et dans **Paramètres › À propos**, où **Les nouveautés et le téléchargement** ouvre sa page. Installez-la par-dessus celle que vous avez, ou lancez `brew upgrade` si elle vient de Homebrew. Vos traitements, vos corrections, vos réglages et vos clés restent.

## Le premier lancement

Sans clé enregistrée ni modèle installé, Kalamu s’ouvre sur **Paramètres**, avec **Bienvenue dans Kalamu**. Choisissez **Enregistrement**, **Scan ou photo**, **Texte existant** ou **Lien YouTube** pour voir où iraient vos documents et ce que cela
coûterait. Regarder n’envoie rien et ne télécharge rien. **Aller directement aux paramètres** passe cette étape.

Il y a deux façons de continuer :

- **Utiliser un modèle sur cet ordinateur.** C’est gratuit, sans compte, et rien ne quitte votre ordinateur. Le modèle est téléchargé une fois, et il est plus lent qu’un modèle en ligne. Voir [Travailler hors ligne](offline.md).
- **Ajouter la clé d’un service en ligne.** C’est plus rapide et souvent plus juste. Vous ouvrez un compte chez le fournisseur, qui facture ce que vous utilisez, et vos fichiers lui sont envoyés.

Vous pouvez avoir les deux, et choisir à chaque traitement. Une vidéo YouTube demande un modèle en ligne. Dès que l’un ou l’autre est en place, Kalamu ne s’ouvre plus sur Paramètres.

## Ajouter une clé d’API

1. Ouvrez **Paramètres** (<kbd>Ctrl</kbd> <kbd>,</kbd> sous Windows et Linux, <kbd>⌘</kbd> <kbd>,</kbd> sur un Mac), puis **Clés d’API**.
2. À côté du fournisseur choisi, **Obtenir une clé** ouvre la page où le fournisseur la crée. Copiez-la. (La version du Mac App Store n’a pas ce bouton : allez sur le site du fournisseur dans votre navigateur.)
3. Collez la clé et cliquez sur **Enregistrer**. Kalamu la teste et dit combien de modèles elle permet d’utiliser.

> **Quel fournisseur choisir ?** Tous lisent bien l’imprimé et l’écriture manuscrite. Si vous n’avez pas de préférence, prenez celui avec lequel votre établissement a déjà un accord, ou Gemini, dont les petits modèles coûtent assez peu pour faire
> des essais sans compter. Vous pouvez ajouter plusieurs clés et [comparer des modèles](review.md#comparer-des-modeles) sur vos propres documents : vous en apprendrez plus qu’avec n’importe quel classement.

### Où la clé est gardée

La clé est gardée par votre système : dans le Gestionnaire d’identification de Windows, dans le Trousseau de macOS ou, sous Linux, dans le trousseau de votre bureau (GNOME Keyring ou KWallet). Elle n’est jamais écrite dans un fichier de Kalamu, et
n’est envoyée qu’à son fournisseur. Vos fichiers vont eux aussi directement de votre ordinateur à ce fournisseur : il n’y a pas de serveur de Kalamu entre les deux.

- **Tester** interroge de nouveau le fournisseur, sans envoyer de document.
- **Modifier** remplace la clé, et **Retirer** la supprime de votre système après confirmation.
- Sous Linux, un trousseau doit être ouvert. S’il n’y en a aucun, comme après une connexion sans mot de passe, Kalamu le dit et n’enregistre rien tant que vous n’en avez pas créé ou déverrouillé un.
