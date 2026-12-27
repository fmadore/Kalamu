---
title: Vos données et leurs copies de sécurité
nav: Vos données
lede: Votre travail est sur votre ordinateur et nulle part ailleurs. Voici comment Kalamu le protège, où il se trouve et comment le déplacer.
description: Où Kalamu garde votre travail, ses copies de sécurité quotidiennes, une copie dans un dossier synchronisé ou sur une clé USB, et comment tout déplacer.
---

[English](../data.md)

Vos traitements, vos corrections, vos projets et les réponses que vous avez payées sont gardés dans un seul fichier, la base de données de Kalamu. Il est sur votre ordinateur : si celui-ci est perdu ou en panne, il disparaît avec lui, sauf s’il y a une copie ailleurs.

## Les copies de sécurité de votre travail {#les-copies-de-securite-de-votre-travail}

Kalamu copie ce fichier de lui-même, une fois chaque jour où vous l’ouvrez. Il garde les trois dernières copies, et en fait une de plus avant qu’une mise à jour ne modifie le fichier. **Paramètres › Stockage › Copies de sécurité** les liste.

Pour revenir à l’une d’elles, cliquez sur **Ouvrir cette copie…**. Kalamu demande confirmation, redémarre et montre votre travail tel qu’il était ce jour-là. Ce que vous aviez n’est pas effacé : c’est gardé à côté des copies, *Mise de côté*.

### Une copie à un second endroit

Une copie sur le même ordinateur ne sert à rien si l’ordinateur est perdu. Sous la liste, **Garder aussi une copie dans un autre dossier…** en met une ailleurs : dans le dossier que OneDrive, Google Drive, iCloud Drive, Dropbox ou Proton Drive synchronise, ou sur une clé USB.

- **La copie contient tout** : le texte de vos sources, vos transcriptions, vos projets, votre dictionnaire. Dans un dossier synchronisé, elle va sur les serveurs du service, comme tout fichier que vous y mettez. Kalamu le dit avant d’écrire quoi que ce soit, et lui-même n’envoie rien.
- **Seule la copie la plus récente y est gardée**, dans un dossier nommé `Kalamu safety copies`. Kalamu la remplace chaque jour, et ne touche à rien d’autre dans le dossier.
- **Si le dossier est inaccessible**, parce qu’un disque est débranché ou un service déconnecté, les Paramètres le disent et Kalamu réessaie la fois suivante.
- **Un projet [gardé sur cet ordinateur](projects.md#garder-un-projet-sur-cet-ordinateur) l’empêche**, parce que chaque copie contient tous les projets.

**Ne plus garder de copie là** arrête tout. La dernière copie reste jusqu’à ce que vous la supprimiez.

### Ouvrir une copie venue d’un autre dossier

Sur un nouvel ordinateur, installez Kalamu et laissez votre service ramener son dossier. Ensuite, sous **Copies de sécurité**, cliquez sur **Ouvrir une copie venue d’un autre dossier…** et choisissez le fichier, nommé comme `jobs-daily-2026-11-25-091204.sqlite`. Kalamu le vérifie d’abord. S’il est abîmé,
incomplet ou fait par une version plus récente, Kalamu le refuse et rien ne change.

Depuis un terminal, `kalamu-cli copies` fait la même chose : voyez [Les copies de sécurité](command-line-settings.md#copies-de-securite).

## Ce que Kalamu garde, et la place que cela prend

**Paramètres › Stockage** montre le dossier de données, et la place que prend chaque partie : modèles hors ligne, traitements et réponses, index de la recherche, pages téléchargées d’une bibliothèque, copies de sécurité, journaux. Sous chacune, une ligne dit ce qu’il vous en coûterait de la vider. Un modèle hors ligne se télécharge de nouveau pour
rien. Les nombres d’une recherche par le sens préparée en ligne ne se refont qu’en payant de nouveau.

**Vider les copies pour l’écoute** libère les enregistrements que Kalamu a convertis pour le lecteur de la relecture. Il les refait quand vous les écoutez.

Vos fichiers restent où vous les avez mis, et Kalamu ne les modifie jamais. Les seuls originaux dans son dossier sont ceux qui sont arrivés avec un [fichier de projet](project-files.md).

## Déplacer les données de Kalamu sur un autre disque

Si le disque de votre système est petit, ou si vous voulez vos données sur un disque chiffré, cliquez sur **Déplacer…** dans **Paramètres › Stockage** quand aucun traitement ne tourne, et choisissez un dossier.

1. Kalamu dit combien il va copier et quelle place il y a, copie tout, et relit chaque fichier pour le vérifier. Vous pouvez continuer à travailler.
2. Cliquez sur **Redémarrer maintenant**, ou attendez d’ouvrir Kalamu la prochaine fois. Kalamu demande avant d’abandonner ce que vous avez saisi sans l’enregistrer. En redémarrant, il reprend ce qui a changé depuis, vérifie encore une fois la base de données, et seulement alors utilise le nouveau dossier.
3. Supprimez l’ancien dossier quand vous n’en avez plus besoin. D’ici là il reste tel quel, avec un court `MOVED.txt` à l’intérieur.

Si quoi que ce soit échoue en route, Kalamu continue avec l’ancien dossier et le dit. S’il ne peut pas lire un fichier ou un dossier, il le nomme et ne déplace rien.

- **Pas dans un dossier synchronisé.** Kalamu refuse un dossier que OneDrive, Dropbox, Google Drive ou iCloud Drive synchronise, pour autant qu’il puisse le savoir : un service qui copie la base pendant que Kalamu y écrit peut l’abîmer. Prenez plutôt une [seconde copie](#une-copie-à-un-second-endroit).
- **Sur un disque externe**, branchez-le avant d’ouvrir Kalamu. S’il manque, Kalamu demande s’il faut **Utiliser le dossier de cet ordinateur** pour cette fois, ou **Quitter**.
- **Pour revenir en arrière**, renommez d’abord l’ancien dossier, ou déplacez-le. Kalamu ne copie pas par-dessus.
- **La version du Mac App Store ne peut pas déplacer son dossier**, que macOS garde pour elle. Celle de l’image disque le peut.
