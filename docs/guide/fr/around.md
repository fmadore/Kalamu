---
title: Se repérer dans l’application
lede: À quoi sert chaque écran, comment suivre vos traitements en faisant autre chose, et où se trouve chaque paramètre.
description: "Les écrans de Kalamu et leur rôle : traitements en arrière-plan, comment en reprendre un, le clavier, la taille du texte et les paramètres."
---

[English](../around.md)

On accède à tout depuis la barre latérale, à gauche.

| Où | À quoi ça sert |
| --- | --- |
| **Nouveau traitement** | Choisir les fichiers, un modèle et un prompt, voir le coût estimé, et lancer |
| **Projets** | Vos documents par projet de recherche, avec tout ce qui en a été lu, une recherche, un dictionnaire des noms et la liste de ce qui reste à vérifier |
| **Chaînes de traitement** | Plusieurs étapes à la suite : lire le texte, le vérifier, puis l’analyser |
| **Tous les traitements** | Tout ce que vous avez lancé, à chercher, trier, renommer ou supprimer |
| **Prompts** | Les consignes données aux modèles, celles que fournit Kalamu et les vôtres, et les questions d’une [décision rapide](quick-decision.md) |
| **Paramètres** | Les clés, les modèles hors ligne, les autres serveurs, les dépenses, le stockage, la langue et la taille du texte |
| **Glossaire** | Des explications simples des mots qu’emploient ces outils, de l’OCR à l’hallucination |

## Suivre vos traitements

La barre latérale classe vos traitements selon ce qu’ils attendent de vous. **À vérifier** vient en premier : une étape d’une [chaîne de traitement](workflows.md) attend que vous lisiez son texte. Viennent ensuite ceux qui sont **En cours**, les
**Inachevés** et les derniers **Terminés**. **Tous les traitements** contient le reste.

### Laisser tourner un long traitement

Deux cents pages peuvent prendre un moment, et vous n’avez pas à rester devant.

- **Fermez la fenêtre.** Si un traitement est en cours, qu’un projet est préparé pour la recherche par le sens, ou qu’une réponse que vous avez demandée n’est pas encore arrivée, Kalamu pose la question. **Continuer en arrière-plan** le laisse travailler derrière une icône : dans la zone de notification sous Windows, dans la barre des menus sur un Mac, et sous Linux dans la zone de notification, si
  votre bureau en affiche une. L’icône dit où en est le travail, rouvre la fenêtre ou met tout en pause.
- **Ou arrêtez-vous là.** **Mettre en pause et quitter** garde chaque page terminée, et attend un instant les pages et les réponses déjà demandées, parce qu’elles sont payées.
- **Attendez la notification.** Elle vous prévient quand un traitement est terminé, quand des pages ont échoué, ou quand une chaîne de traitement a un texte à vous faire vérifier. Le bouton de la barre des tâches, ou l’icône du Dock, montre l’avancement.

Kalamu empêche l’ordinateur de se mettre en veille pendant un traitement. Sur un Mac, fermer la fenêtre ne quitte jamais l’application : c’est <kbd>⌘</kbd> <kbd>Q</kbd>, après confirmation.

### Reprendre un traitement

Un traitement en pause ou interrompu est listé sous **À reprendre**. Cliquez sur son nom pour voir où il s’est arrêté, ce qui n’envoie rien. Cliquez sur **Reprendre** pour continuer : seules les pages qui restent vont au même fournisseur, et sont payées comme d’habitude.

### Plusieurs traitements à la fois

Dans **Tous les traitements**, cochez ceux que vous voulez et choisissez **Ajouter à un projet…** pour mettre leurs documents dans un projet. Le menu **⋯** d’un traitement, ici et en haut de sa propre page, permet de le renommer, de l’ajouter à un projet ou de le supprimer.

## Au clavier

La [liste des raccourcis](https://kalamu.frederickmadore.com/guide/fr/shortcuts.html) les donne tous, pour chaque système. Kalamu les montre aussi, sous **Clavier** dans son **Glossaire**. Ces quatre-là servent dès le premier jour :

| | Windows et Linux | Mac |
| --- | --- | --- |
| Ouvrir Nouveau traitement | <kbd>Ctrl</kbd> <kbd>N</kbd> | <kbd>⌘</kbd> <kbd>N</kbd> |
| Chercher dans l’écran où vous êtes | <kbd>Ctrl</kbd> <kbd>F</kbd> | <kbd>⌘</kbd> <kbd>F</kbd> |
| En relecture, marquer la page comme relue ou enregistrer votre correction | <kbd>Ctrl</kbd> <kbd>Entrée</kbd> | <kbd>⌘</kbd> <kbd>Retour</kbd> |
| En relecture, aller au passage suivant où deux modèles diffèrent | <kbd>F</kbd> | <kbd>F</kbd> |

Tout est accessible avec <kbd>Tab</kbd>. Sa première pression montre **Aller au contenu principal**, qui passe la barre latérale. Sur un Mac, <kbd>Tab</kbd> ne s’arrête qu’aux champs de texte, sauf si *Navigation au clavier* est activée dans Réglages Système › Clavier ;
<kbd>Option</kbd> <kbd>Tab</kbd> s’arrête à chaque commande.

## La taille du texte

**Paramètres › Général** commence par **Apparence et langue** : le thème (clair, sombre, ou celui du système), la langue de l’interface et deux tailles.

- **Taille de l’interface** change tout ce qui est dans la fenêtre. <kbd>Ctrl</kbd> <kbd>+</kbd> et <kbd>Ctrl</kbd> <kbd>−</kbd> le font depuis n’importe quel écran (<kbd>⌘</kbd> sur un Mac). Dans la relecture d’un scan, les mêmes touches agrandissent le scan.
- **Taille du texte relu** ne change que le texte que vous vérifiez et corrigez en relecture.

## Trouver un paramètre

Tapez dans **Chercher un paramètre**, en haut des **Paramètres** : *sauvegarde* trouve vos copies de sécurité, *plafond mensuel* votre limite de dépenses. Ou allez à la section qu’il vous faut :

| Section | Ce qu’elle contient |
| --- | --- |
| **Clés d’API** | La clé de chaque fournisseur, et le nombre de requêtes par minute qu’il accepte ([Ajouter une clé d’API](install.md#ajouter-une-clé-dapi)) |
| **Modèles hors ligne** | Les modèles à télécharger et à utiliser sur cet ordinateur ([Travailler hors ligne](offline.md)) |
| **Ollama et autres serveurs** | Les modèles qui tournent sur un serveur à vous, ou de votre établissement ([Ollama et autres serveurs](other-servers.md)) |
| **Général** | Le thème, la langue, les tailles du texte, le nombre de pages lues à la fois, la liste des modèles et des prix, la ligne de commande |
| **Stockage** | L’endroit où votre travail est gardé, la place qu’il prend et vos copies de sécurité ([Vos données](data.md)) |
| **Dépenses** | Ce que chaque mois a coûté, et un plafond pour le mois ([Les coûts](costs.md)) |
| **À propos** | Votre version, ce guide, et un fichier à joindre quand quelque chose ne va pas ([En cas de problème](help.md)) |
