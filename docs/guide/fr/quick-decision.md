---
layout: guide
lang: fr
title: Décision rapide
order: 3.5
lede: "Quelques questions fermées posées à chaque fichier, par exemple « Cette page est-elle manuscrite ? », avec pour chaque réponse le degré de certitude du modèle. Utile pour trier des milliers de fichiers avant d’en lire un seul de près."
description: "Faire un jeu de questions pour une décision rapide dans Kalamu, chaque sorte de question avec un exemple, et ce qu’il faut garder en tête en les écrivant."
---

[English](../quick-decision.md)

Une décision rapide pose la même courte liste de questions fermées à chaque fichier : cette page
est-elle manuscrite, de quelle sorte de document s’agit-il, est-elle lisible. Un modèle de
décision répond à chaque question pour chaque fichier par des probabilités plutôt que par un
texte : vous pouvez ainsi trier une boîte de numérisations avant d’en lire quoi que ce soit de
près.

Les questions sont gardées dans un **jeu de questions**, enregistré sous un nom et réutilisé d’un
traitement à l’autre.

## Jeux de questions

Les jeux de questions sont rangés à côté des prompts : ouvrez **Prompts** dans la barre latérale,
puis l’onglet **Jeux de questions**. La liste de gauche contient vos jeux enregistrés ; celui que
vous choisissez s’ouvre à droite. Faire, modifier et partager des jeux de questions n’envoie rien
nulle part : ils restent sur cet ordinateur jusqu’à ce qu’un traitement les pose.

### Faire un jeu de questions

1. Cliquez sur **Nouveau jeu de questions**. Il commence avec une question et le nom *Mes
   questions* : donnez-lui un **Nom** que vous reconnaîtrez et, si vous le souhaitez, une
   **Description**.
2. Écrivez la première **Question** telle que le modèle doit la lire, par exemple *Cette page
   est-elle manuscrite ?*.
3. Choisissez sa **Réponse** : **Oui ou non**, **Un choix parmi plusieurs** ou **Une échelle**
   (chacune est décrite plus bas).
4. Cliquez sur **Ajouter une question** pour chaque question suivante. **Monter la question 2**,
   **Descendre la question 2** et **Retirer la question 2** (les flèches et la croix à côté de
   chaque question) les mettent dans l’ordre ou en retirent une.
5. Cliquez sur **Enregistrer**. Si quelque chose empêche d’enregistrer le jeu, la phrase qui dit
   quoi apparaît à côté, et le curseur s’y place.

**Dupliquer** fait une copie du jeu à modifier sans toucher au premier, et **Supprimer** l’efface
une fois que vous avez confirmé. Les traitements déjà faits gardent les questions qu’ils ont
posées.

### Les trois sortes de questions

**Oui ou non.** *Cette page est-elle manuscrite ?* Deux champs facultatifs, **Ce que veut dire
« oui » (facultatif)** et **Ce que veut dire « non » (facultatif)**, disent ce que signifie chaque
réponse quand la question ne le dit pas d’elle-même : par exemple *La plus grande partie du texte
est écrite à la main*. La réponse est la probabilité d’un oui.

**Un choix parmi plusieurs.** *De quelle sorte de document s’agit-il ?*, avec des **Choix** comme
*lettre*, *rapport* et *formulaire imprimé*. Chaque choix a un nom et, au besoin, ce qu’il veut
dire (*Un formulaire imprimé, puis rempli à la main*). Une question prend de 2 à 255 choix ;
**Ajouter un choix** en ajoute un, et les flèches et la croix à côté de chacun le déplacent ou le
retirent. La réponse donne une probabilité pour chaque choix.

**Une échelle.** *Cette page est-elle lisible ?*, avec des **Niveaux, du plus bas au plus haut**
comme *Illisible*, *Difficile à lire* et *Facile à lire*. Une échelle a de 2 à 10 niveaux, chacun
décrit en quelques mots ; **Ajouter un niveau** en ajoute un. Dix est le maximum pour qu’un jeu
fonctionne avec tous les modèles de décision, dont certains n’en prennent pas plus. La réponse
donne une probabilité pour chaque niveau.

### Bien écrire ses questions

- **Demandez ce que le fichier seul permet de dire.** Le modèle voit la page, l’image ou le texte,
  rien d’autre à son sujet.
- **Nommez les choix avec des mots simples.** Le modèle lit le nom de chaque choix et ce qu’il
  veut dire : *formulaire imprimé* fonctionne mieux que *FI*.
- **Gardez le jeu tel quel une fois que vous vous fiez à ses réponses.** Ajouter ou retirer une
  question modifie un peu les autres réponses : un seuil que vous avez choisi (garder les pages
  au-dessus de 0,8, par exemple) vaut pour le jeu tel qu’il était quand vous l’avez choisi. Pour
  essayer une variante, **Dupliquez** le jeu et modifiez la copie.

### Le nom dans les exports

Sous **Options avancées**, chaque question a un **Nom dans les exports** : la colonne qui contient
ses réponses dans les tableaux exportés, par exemple `cette_page_est_elle_manuscrite`. Laissez-le
vide et Kalamu en donne un à partir du texte de la question quand le jeu est enregistré. Le modèle
ne le voit jamais. Une fois donné, il reste le même si vous reformulez la question, si bien que les
exports faits avant et après correspondent toujours ; ne le changez que si vous voulez un autre nom
de colonne. Il peut contenir des lettres, des chiffres, `-` et `_`, jusqu’à 64, sans espace ni
accent.

### Partager un jeu de questions

**Exporter…** écrit le jeu choisi dans un fichier à envoyer à un collègue ou à garder avec vos
données. **Importer…** ajoute les jeux d’un tel fichier comme jeux à vous, sous un nouveau nom
quand l’un des vôtres porte déjà le sien : un import ne remplace jamais les vôtres. Un fichier de
prompts est refusé ici, et un fichier de jeux de questions est refusé par **Importer…** des prompts.

En ligne de commande, `kalamu-cli questions` fait tout cela :
voir [Modèles, configurations et chaînes de traitement](command-line-pipelines.md#jeux-de-questions).
