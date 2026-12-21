---
layout: guide
lang: fr
title: Premiers pas
nav: Premiers pas
order: 1
lede: "Kalamu est une application de bureau gratuite pour Windows, macOS et Linux. Elle lit les documents numérisés et manuscrits et transcrit les enregistrements, puis corrige, traduit et analyse leur texte, avec le fournisseur d’IA de votre choix ou hors ligne, et vous permet de vérifier chaque résultat face à sa source."
description: "Installer Kalamu, ajouter une clé d’API ou un modèle hors ligne, et se repérer dans l’application."
---

[English](../index.md)

Ce guide vous accompagne de l’installation de Kalamu jusqu’à l’export de résultats que vous avez
vérifiés. Chaque chapitre se lit seul. Si vous débutez, lisez celui-ci, puis
[Votre premier traitement](first-job.md).

![Une page de document à côté du texte que deux modèles en ont tiré, avec leurs différences surlignées](../../store/screenshots/windows/fr/01-comparison.png)
*La relecture : la source à gauche, le texte à côté, et en jaune ce que deux modèles ont lu différemment.*

## Ce qu’il vous faut

- **Un ordinateur** : un PC sous Windows 11 (Intel, AMD ou Snapdragon), un Mac avec une puce
  Apple et macOS 14 ou plus récent, ou un PC Linux x86-64 (Ubuntu 24.04 ou plus récent,
  Debian 13 ou une autre distribution récente).
- **De quoi faire la lecture**, au choix :
  - une **clé d’API** de Google (Gemini), OpenAI, Anthropic (Claude) ou Mistral. Vous payez le
    fournisseur pour ce que vous utilisez, en général quelques centimes pour un premier
    traitement. Kalamu lui-même est gratuit et ne prend rien ;
  - ou un **modèle hors ligne**, téléchargé une fois pour toutes dans l’application : Whisper pour
    les enregistrements, Tesseract pour l’imprimé net, de petits modèles pour les pages plus
    difficiles et pour les analyses. Rien n’est envoyé et rien n’est facturé, mais ces modèles
    sont plus lents et moins bons que les modèles en ligne. Voir
    [Travailler hors ligne](offline.md).

Si votre université héberge des modèles pour ses membres, ou si un ordinateur de votre
bureau fait tourner Ollama, Kalamu peut aussi s’en servir : voir
[Ollama et autres serveurs](other-servers.md).

L’application fonctionne sans Python, ligne de commande ni compte Kalamu.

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

## Trouver un paramètre

Dans **Paramètres**, saisissez *sauvegarde* ou *plafond mensuel* dans **Chercher un paramètre**,
puis choisissez un résultat. Cette recherche locale est gratuite et ne change aucun réglage.
Dans une fenêtre étroite, choisissez une section dans la liste. **Général** commence par le
thème, la langue et les deux réglages de taille du texte.

Dans **Stockage**, vérifiez la date de la dernière copie de sécurité avant d’en ouvrir une.
Dans **Dépenses**, le montant près du plafond mensuel reste celui du mois en cours, même
quand vous consultez une autre année.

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

## Se repérer dans l’application

Tout se trouve dans la barre latérale, à gauche :

| Où | À quoi ça sert |
| --- | --- |
| **Nouveau traitement** | Choisir les fichiers, un modèle et un prompt, voir le coût estimé, et lancer. |
| **Projets** | Vos documents regroupés par projet de recherche, avec tout ce qui en a été lu, une recherche, un dictionnaire des noms et la liste de ce qui reste à vérifier. |
| **Chaînes de traitement** | Plusieurs étapes à la suite : lire le texte, le vérifier, puis l’analyser. |
| **Tous les traitements** | Retrouver, trier, renommer ou supprimer les traitements que vous avez lancés. |
| **Prompts** | Les consignes données aux modèles : celles que fournit Kalamu et les vôtres. Son onglet **Jeux de questions** contient les questions d’une [décision rapide](quick-decision.md). |
| **Paramètres** | Les clés d’API, les modèles hors ligne, les autres serveurs, les dépenses, le stockage, la langue, l’apparence et la taille du texte. |
| **Glossaire** | Des explications simples des mots qu’emploient ces outils, de l’OCR à l’hallucination. |

**Tous les traitements** et le nombre de traitements restent visibles au-dessus de la liste
quand vous la faites défiler. Un traitement en pause ou interrompu visible sous **À reprendre**
n’apparaît qu’une fois dans la barre latérale. Cliquez sur son nom pour voir où il s’est arrêté.
Cette consultation est gratuite et rien n’est envoyé. **Reprendre** poursuit le traitement
avec le même fournisseur, qui peut recevoir et facturer le travail restant.

Dans **Tous les traitements**, cochez deux lignes et choisissez un projet sous
**Ajouter à un projet…**. Quand la barre d’actions disparaît, le clavier revient à
la première ligne sélectionnée. Pour renommer un traitement, ouvrez son menu et
choisissez **Renommer**. Appuyez sur <kbd>Entrée</kbd> pour enregistrer ou sur
<kbd>Échap</kbd> pour annuler. Le focus revient au bouton du menu de la ligne,
ou au champ de recherche si le nouveau nom ne correspond plus à la recherche.

Dans **Chaînes de traitement**, la rubrique **Exécutions** affiche les étapes qui vous
attendent avant les exemples. Même si un traitement est terminé, l’étape suivante peut
attendre votre relecture. Si Kalamu propose de remplacer le même modèle à plusieurs
étapes, un seul avis les énumère. Vous décidez du remplacement pour chaque étape.

Choisissez **Clavier** dans le **Glossaire**, dans la bulle d’aide d’un terme ou dans
**Paramètres › À propos** pour accéder aux raccourcis de votre système.

Au clavier, la première pression sur <kbd>Tab</kbd> fait apparaître **Aller au contenu
principal** : appuyez sur <kbd>Entrée</kbd> pour passer la barre latérale et arriver directement
aux commandes de l’écran. Sur un Mac, <kbd>Tab</kbd> ne s’arrête qu’aux champs de texte, sauf si
*Navigation au clavier* est activée dans Réglages Système › Clavier ;
<kbd>Option</kbd>+<kbd>Tab</kbd> s’arrête à chaque commande.

## Trois choses à savoir avant de commencer

- **Une IA peut écrire un texte fluide et faux.** Un modèle peut sauter une ligne, moderniser une
  orthographe ou écrire un nom qui n’est pas sur la page, et il le fera avec la même assurance.
  Kalamu est conçu pour la vérification : comparez toujours quelques pages avec la source avant
  de vous fier à un résultat.
- **Ce que le modèle a écrit n’est jamais effacé.** Vos corrections sont gardées à côté, et chaque
  export indique quel modèle, quel prompt et quels réglages ont produit le texte.
- **Vous ne payez jamais deux fois le même travail.** Les résultats sont enregistrés page par
  page. Un traitement interrompu reprend là où il s’était arrêté, et redemander la même chose
  avec les mêmes réglages ne coûte rien.
