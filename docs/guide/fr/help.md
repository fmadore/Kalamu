---
title: Quand quelque chose ne va pas
nav: En cas de problème
lede: Les problèmes courants, et ce qu’il faut faire pour chacun.
description: "Une clé qui ne fonctionne pas, des pages en échec, un texte coupé, un modèle hors ligne lent, un disque plein : les problèmes courants et que faire."
---

[English](../help.md)

## Une clé ne fonctionne pas

Cliquez sur **Tester** à côté d’elle, dans **Paramètres › Clés d’API**.

- **Le fournisseur refuse la clé.** Vérifiez que vous l’avez copiée en entier, qu’elle n’a pas été supprimée sur le site du fournisseur, et que la facturation est configurée sur le compte. La plupart des fournisseurs refusent une clé sans elle, même pour les modèles bon marché.
- **Un proxy ou un pare-feu a répondu à la place du fournisseur.** Votre réseau a arrêté la requête. Kalamu passe par le proxy de votre système : demandez aux personnes qui gèrent le réseau de le laisser joindre le fournisseur, ou essayez une autre connexion. Un proxy qui demande un nom et un mot de passe ne
  peut pas encore être utilisé.

## Un traitement s’est arrêté, ou des pages ont échoué

Ouvrez le traitement. Chaque page en échec dit pourquoi. Le plus souvent, la connexion a été coupée, le fournisseur était surchargé, ou il a refusé la page. **Relancer les pages en échec** ne renvoie que celles-là.

- **Le fournisseur demande à Kalamu de ralentir.** Les comptes ont une limite de requêtes par minute, et les nouveaux une limite basse. Kalamu attend le temps demandé, puis continue plus lentement. Si vous connaissez votre limite, indiquez-la dans **Paramètres › Clés d’API**, sous **Plus de choix** :
  **Requêtes par minute, au plus**.
- **La connexion a été coupée.** Après trois échecs de suite, Kalamu se met en pause et indique *Mis en pause par Kalamu*. Il reprend de lui-même dès que le fournisseur répond de nouveau. Rien n’est perdu ni payé deux fois.
- **Une analyse est revenue vide.** Kalamu réessaie avec plus de réflexion, si le modèle le permet, et garde la première réponse complète. S’il n’en vient aucune, choisissez un autre modèle plutôt que de relancer.
- **Une traduction ou une correction est revenue vide.** La page échoue, et Kalamu ne redemande pas de lui-même. **Relancer les pages en échec** demande une fois de plus. Si elle revient encore vide, [nommez sa langue](offline.md#les-textes-en-langues-africaines) dans le prompt, ou prenez un autre modèle pour cette page.
- **Le traitement a disparu de l’écran.** Regardez sous **À reprendre**, en bas de la barre latérale.

Kalamu garde l’ordinateur éveillé pendant un traitement. En mode moins cher, ce n’est pas nécessaire : le fournisseur fait le travail, et Kalamu récupère les réponses plus tard.

## Le texte est coupé, ou des lignes manquent {#texte-coupe}

- **La page est signalée comme tronquée.** La réponse a atteint la longueur maximale que le modèle peut écrire. Envoyez moins de pages à la fois.
- **Des lignes manquent au milieu.** C’est une erreur du modèle. Faites lire la page par un second modèle et [comparez](review.md#comparer-des-modeles), ou prenez-en un plus puissant pour ces pages.
- **Deux pages sont sur une seule image.** Laissez Nouveau traitement les scinder, pour que chaque page soit lue séparément.
- **`[tbl-0.html](tbl-0.html)` se trouve là où la page a un tableau.** Jusqu’à la version 2.2.0, Kalamu perdait les tableaux lus par Mistral OCR. Faites lire de nouveau le document dans un nouveau traitement, avec le même modèle et les mêmes réglages : seules les pages privées de leurs tableaux sont payées une seconde fois.
- **Ce que dit quelqu’un manque dans une transcription faite sur cet ordinateur.** Jusqu’à la version 2.3.0, une voix enregistrée très bas pouvait passer pour un silence. Transcrivez de nouveau l’enregistrement dans un nouveau traitement, avec le même modèle et les mêmes réglages : seules les parties où dix secondes ou plus sont sans un mot sont réécoutées.
- **Une transcription de Gemini Transcribe 1 n’a qu’une heure pour plusieurs minutes.** C’était le cas jusqu’à la version 2.3.0 quand les locuteurs n’étaient pas identifiés. Un nouveau traitement avec les mêmes réglages donne une heure à chaque phrase ou presque, et ces parties sont payées une seconde fois.

## Un modèle hors ligne est lent, ou manque de mémoire

La lenteur est normale sur un ordinateur sans processeur graphique utilisable, surtout pour les modèles OCR et de langue. Prenez-en un plus petit, Tesseract pour l’imprimé net, ou un modèle en ligne. Voir [À quelle vitesse ?](offline.md#a-quelle-vitesse)

Si une page échoue parce que *l’ordinateur a manqué de mémoire*, fermez d’autres applications, puis cliquez sur **Relancer les pages en échec**. Kalamu a déjà essayé deux fois. Si cela se reproduit, prenez un modèle plus petit.

## Un serveur à vous ne répond pas

Kalamu dit pourquoi en une phrase. [Ollama et autres serveurs](other-servers.md#quand-cela-ne-marche-pas) les liste toutes, avec ce qu’il faut vérifier.

## Le coût est plus élevé que prévu

Regardez ce que le traitement a réellement consommé, sur sa page. Une estimation repose sur des moyennes. De longues pages manuscrites, un journal lu avec un autre prompt que *Journal ou magazine*, de longues réponses et un niveau de réflexion élevé peuvent tous coûter plus. La prochaine fois, fixez
[un plafond](costs.md#tenir-un-budget), prenez un modèle plus petit, ou utilisez le [mode moins cher](costs.md#trois-facons-de-payer-moins).

## Où sont mes résultats ?

Dans Kalamu, sur votre ordinateur, jusqu’à ce que vous supprimiez le traitement. [Exportez](export.md)-les pour vous en servir ailleurs.

Supprimer un traitement supprime vos corrections et retire ses résultats de vos projets. Les réponses du modèle sont gardées, pour que vous ne payiez jamais de nouveau les mêmes pages, jusqu’à ce que **Supprimer les résultats inutilisés**, dans **Paramètres › Stockage**, les retire. Vos propres fichiers ne sont
jamais touchés. Ce que vous supprimez reste aussi dans les [copies de sécurité](data.md#les-copies-de-securite-de-votre-travail) pendant trois jours d’utilisation.

## Le disque est plein

Kalamu met le traitement en pause et nomme le disque. Les pages déjà lues sont gardées. Libérez de la place, puis cliquez sur **Reprendre**. **Paramètres › Stockage** montre ce que Kalamu prend lui-même. Un traitement demande au moins 1 Go libre sur le disque des données de Kalamu, et 256 Mo là où les résultats
sont écrits.

## Kalamu ne peut pas lire sa base de données

Une coupure de courant ou un disque défaillant peuvent l’abîmer. Kalamu le dit au démarrage, et propose **Ouvrir la copie**, avec sa date, ou **Démarrer avec une liste vide** s’il n’y a pas encore de copie. Le fichier abîmé est gardé, jamais effacé, dans le dossier que le message indique. **Quitter** ne change rien.

Certains dégâts n’apparaissent qu’un moment après l’ouverture. Kalamu demande alors s’il faut ouvrir la copie la plus récente à la place.

## Un écran ne fonctionne plus

Ce que vous avez enregistré est en sécurité, et les traitements en cours continuent. Cliquez sur **Revenir en arrière**, ou choisissez un autre écran. S’il ne marche toujours pas, cliquez sur **Recharger la fenêtre**, et merci de [le signaler](#signaler-un-problème).

## Signaler un problème

1. Dans **Paramètres › À propos**, cliquez sur **Enregistrer un fichier de diagnostic…**. Il rassemble les journaux de Kalamu, ses réglages et les versions de ce qui le fait tourner. La fenêtre liste chaque fichier avant l’enregistrement.
2. Cliquez sur **Signaler un problème**, à côté. Un formulaire s’ouvre sur GitHub. Joignez le fichier, et dites ce que vous faisiez.

Le fichier de diagnostic ne contient jamais vos documents, ni aucun texte lu dans ceux-ci, ni vos prompts, vos clés, votre nom d’utilisateur ou les adresses de vos serveurs. Kalamu n’envoie rien de lui-même, et vous pouvez ouvrir le fichier pour le constater.

Depuis un terminal, `kalamu-cli diagnostics save` écrit le même fichier : voyez [Diagnostic et version](command-line-settings.md#diagnostic-et-version).

## Questions

**Kalamu est-il vraiment gratuit ?** Oui. Il est gratuit et libre, avec toutes ses fonctions. Vous ne payez que le fournisseur que vous choisissez, si vous en choisissez un.

**Dans quelles langues fonctionne-t-il ?** L’interface est en anglais, en français et en allemand. Vos documents peuvent être dans n’importe quelle langue que le modèle sait lire.

**Puis-je me fier au résultat ?** Autant que vous l’avez vérifié. Kalamu rend la vérification rapide et en garde la trace. Il ne peut pas rendre un modèle fiable.

**Entraîne-t-il un modèle sur mes documents ?** Kalamu, non. Ce qu’un fournisseur peut faire est dans ses conditions : voir [Où vont vos fichiers](costs.md#où-vont-vos-fichiers).

**Autre chose ?** Ouvrez un [ticket](https://github.com/fmadore/Kalamu/issues) sur GitHub, ou cherchez le mot dans le [glossaire](https://kalamu.frederickmadore.com/guide/fr/glossary.html).
