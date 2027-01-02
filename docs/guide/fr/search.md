---
title: Chercher dans un projet et vérifier des citations
nav: Recherche et citations
lede: Retrouver un mot dans son contexte, un article paru deux fois, un passage par son sens, ou la source de chaque citation de votre brouillon.
description: Recherche dans le texte de vos documents, mots en contexte, passages repris, recherche par le sens et sa carte, réponses avec leurs passages, citations vérifiées.
---

[English](../search.md)

**Recherche**, dans le panneau latéral d’un projet, lit le texte tel que vous l’avez corrigé. Il y a cinq façons de demander.

| Choisissez | Pour | Quelque chose est envoyé ? |
| --- | --- | --- |
| **Mots** | Trouver les passages qui contiennent vos mots | Jamais |
| **Mots en contexte** | Voir chaque endroit où figure un mot, ligne par ligne, et le compter | Jamais |
| **Citations** | Vérifier que ce que vous citez est bien ce que dit la source | Jamais |
| **Passages repris** | Voir ce qu’un document partage avec les autres : une reprise, un abrégé, un communiqué paru dans plusieurs journaux | Jamais |
| **Sens** | Trouver les passages qui parlent de votre sujet avec d’autres mots | Seulement si vous choisissez un modèle en ligne |

Chaque recherche dit ce qu’elle a lu et ce qu’elle n’a pas lu (documents pas encore lus, pages en échec), pour qu’un résultat vide ne passe jamais pour la preuve d’une absence.

## Trouver un passage

Sous **Mots**, tapez ce que vous cherchez. Les majuscules, les accents et les voyelles brèves de l’arabe ne comptent pas, ni la
façon dont une lettre est dessinée : `XIXe` trouve `XIXᵉ`, `الإسلام` trouve `الإســلام`, et l’arabe est trouvé sous les formes que certains PDF lui donnent. Cliquez sur un résultat pour ouvrir sa source à ce passage précis, et sur **Retour** pour
revenir à la liste.

**Filtres** limite la recherche à une collection, une étiquette, une tâche ou un état de relecture, et demande les mots n’importe où sur une page ou à quelques mots les uns des autres. Cochez **Chercher aussi ce que
les modèles en ont écrit : analyses et tables des matières** pour y regarder également. Ce qu’un modèle a écrit est marqué **Écrit par un modèle**, et ce que vous y avez ajouté **Écrit par vous**.

Si la recherche vous semble en retard sur vos textes, dépliez **Comment Kalamu prépare le texte pour la recherche** pour reconstruire son index.

## Un mot en contexte

**Mots en contexte** relève chaque endroit où figure un mot, une ligne par occurrence, avec les mots qui le précèdent et le suivent. Il répond aux questions d’usage : qui est appelé *imam*, et quand apparaît
*laïcité* ?

1. Saisissez le mot et cliquez sur **Relever**. `*` remplace n’importe quelles lettres (`imam*` trouve *imams* et *imamat*), et `OU` en capitales entre deux mots trouve l’un ou l’autre.
2. Ouvrez **Options** pour **Ignorer les accents**, **Distinguer les capitales** ou chercher des **Mots proches les uns des autres**. **Graphies des imprimés anciens** confond *u* et *v*, *i* et *j*, *ſ* et *s*, et
   réunit les mots coupés en fin de ligne. **Datés de** ne lit que les documents des années que vous donnez.
3. Cliquez sur une ligne pour la lire sur sa page.

Ici les accents comptent, parce que *ou* et *où* sont deux mots, et seuls les mots entiers sont relevés.

| Regardez | Pour savoir |
| --- | --- |
| **Dans le temps** | La fréquence du mot pour 10 000 mots, par année ou par décennie |
| **Par document** | La fréquence du mot dans chaque document |
| **Mots souvent à côté** | Ce qui se trouve à cinq mots au plus de lui, plus souvent qu’ailleurs sur les mêmes pages |

**Exporter les lignes…** et **Exporter les fréquences…** écrivent des classeurs Excel, chacun accompagné d’un CSV.

Avant de citer un chiffre, sachez ce qui a été compté. Chaque document compte une fois, dans la lecture que vous avez retenue ou dans la seule qu’il ait. Les documents qui ont plusieurs lectures et aucune retenue sont
laissés de côté, et nommés. **Texte lu**, sous **Options**, compte plutôt dans les traductions, ou dans le texte d’une seule tâche. Enfin, un mot mal lu par un modèle n’est pas trouvé : vérifiez quelques lignes sur leurs pages.

## Vérifier vos citations

Avant d’envoyer un chapitre, laissez **Citations** comparer ce qu’il cite à vos documents. Votre brouillon est seulement lu, sur votre ordinateur.

- **Une citation** : collez-la et cliquez sur **La vérifier**. Écrivez `[...]` là où elle est coupée.
- **Tout un brouillon** : cliquez sur **Vérifier un brouillon…** et choisissez le fichier, un `.docx` de Word, un `.odt` de LibreOffice ou un `.rtf`. Kalamu vérifie chaque passage d’au moins cinq mots entre guillemets, et
  chaque paragraphe détaché comme une citation, dans le texte, les notes de bas de page et les notes de fin.

| Verdict | Ce qu’il veut dire |
| --- | --- |
| **Exacte** | Tous les mots, dans l’ordre. Les capitales, la ponctuation et les espaces ne sont pas comparées |
| **Proche** | Quelques mots diffèrent |
| **Diffère** | C’est bien ce passage, changé à plusieurs endroits |
| **Introuvable** | Dans aucun des textes lus. Elle vient peut-être d’un ouvrage hors du projet, ou d’une page non lue, ou mal lue |

Pour **Proche** et **Diffère**, votre brouillon et la source sont affichés l’un au-dessus de l’autre, avec les mots qui diffèrent soulignés et ▵ là où il manque des mots. **Ouvrir en relecture** montre la page : l’erreur
peut être la vôtre, ou celle du modèle. Si votre note donne un numéro de page, Kalamu le compare à la page trouvée, et dit quand tout un document est décalé de quelques pages, comme après une préface.

**Exporter la liste et un rapport…** écrit un classeur, un CSV et un rapport Word pour travailler. Une citation que vous avez traduite vous-même n’est pas dans l’original : choisissez la traduction sous **Texte lu** pour la
vérifier dans celle que Kalamu a faite.

## Articles et passages repris {#passages-repris}

Un journal a imprimé le même communiqué qu’un autre, ou abrégé son article. **Passages repris** part d’un document et montre ce qu’il partage avec les autres, mot pour mot ou presque.

![Un paragraphe d’un bulletin à côté du journal qui l’a imprimé, avec les mots qui diffèrent marqués dans les deux, et les boutons pour dire ce que c’est](../images/fr/reused-passages.png)
*Un même texte, imprimé deux fois : les mots qui diffèrent sont marqués dans les deux.*

1. Choisissez **Passages repris**, puis le document. Le menu d’un document a aussi **Chercher ses passages repris**. Pour un seul paragraphe, sélectionnez ses mots dans la relecture et cliquez sur **Chercher ailleurs**.
2. Lisez chaque passage à côté de son double. Les mots qui diffèrent sont marqués dans les deux textes, et ▵ signale un endroit où l’autre a des mots que celui-ci n’a pas. **Ouvrir en relecture** mène à la page de l’un ou de l’autre.
3. Dites ce que c’est : **Reprise probable**, **Formule**, **Sans rapport** ou **Non tranché**, avec une note si vous le souhaitez. Ce que vous avez appelé formule vient en dernier dans les recherches suivantes.

**Options** limite la recherche à une collection, une étiquette ou quelques années, et règle les **Mots en commun au minimum**. Kalamu en demande 25 : en dessous, il trouve surtout des titres, des formules et des noms d’institutions.

**Exporter la liste…** écrit ce qui a été trouvé. **Exporter les décisions…**, affiché tant qu’aucun document n’est choisi, écrit tout ce que vous avez dit. Chaque ligne donne les deux documents avec leurs dates, leurs clés de citation et leurs pages, les deux textes et votre décision.

> **Kalamu ne dit jamais qui a repris l’autre.** La plus ancienne copie de votre projet n’est pas forcément la première imprimée, et deux journaux ont pu puiser dans un troisième. Quand vous corrigez l’un des deux textes après avoir décidé, le passage le dit : regardez-le de nouveau.

## La recherche par le sens, et la carte {#la-recherche-par-le-sens-et-la-carte}

**Sens** trouve les passages qui parlent de votre sujet avec des mots auxquels vous n’aviez pas pensé. *Les conflits fonciers* peut faire ressortir *la querelle à propos du terrain à côté du marché*.

![Une recherche par le sens : une question en mots simples, et les documents les plus proches avec leurs passages](../../store/screenshots/windows/fr/05-search.png)
*Une question dans vos mots trouve les passages qui le disent dans les leurs, chacun avec sa proximité.*

Elle s’appuie sur des nombres (des plongements) qu’un modèle calcule à partir de votre texte : chaque projet se prépare donc une fois.

1. Choisissez **Sens**, puis un modèle. **EmbeddingGemma 2** fonctionne sur votre ordinateur après un téléchargement dans **Paramètres › Modèles hors ligne** : rien n’est envoyé et rien n’est payé. Gemini, OpenAI et Mistral
   sont plus rapides et coûtent peu. Kalamu demande d’abord votre accord, car le texte des documents, puis chaque question que vous tapez, leur est envoyé. Un modèle sur
   [un serveur à vous](other-servers.md#pour-la-recherche-par-le-sens) peut le faire aussi.
2. Regardez le coût estimé et lancez la préparation. Vous pouvez la mettre en pause, et la reprendre plus tard.
3. Tapez une question ou une description. Chaque document est classé selon son passage le plus proche, quelle que soit sa longueur.

Quand vous corrigez un texte, Kalamu dit combien de pages ont changé et propose de les mettre à jour. Il ne le fait jamais de lui-même avec un modèle payant.

### La carte

![La carte d’un projet regroupée par collection, un document choisi avec ses plus proches voisins](../images/fr/map.png)
*La carte : un document choisi, et les documents les plus proches de lui.*

**Carte** montre chaque document sous la forme d’un point, près de ceux qui lui ressemblent, regroupés par collection ou par étiquette. Choisissez un point pour lister ses plus proches voisins.

Voyez-la comme une porte d’entrée, pas comme un résultat. Les places sont approximatives, les axes ne veulent rien dire, et le point d’un long document est une moyenne de tout ce qu’il contient. Les documents qui se
recouvriraient sont dessinés un peu écartés ; zoomez pour les voir à leur place.

### Images, enregistrements et vidéos

EmbeddingGemma 2 peut aussi placer des photographies, des pages de PDF, des enregistrements et des vidéos à côté de vos textes, sur votre ordinateur. Téléchargez **EmbeddingGemma 2 — images, audio et vidéo** dans **Paramètres ›
Modèles hors ligne**, choisissez **Préparer images, audio et vidéo**, puis cochez **Inclure les images, l’audio et la vidéo** dans les filtres. Chaque résultat dit ce qu’il est, avec sa page ou son moment.

## Une réponse à partir des passages trouvés

Sous les résultats d’une recherche par le sens, **Écrire une réponse à partir de ces passages** demande à un modèle quelques phrases qui les rassemblent.

- **Chaque phrase porte ses citations.** Kalamu vérifie que chacune se trouve mot pour mot dans son passage. Une phrase dont les citations sont introuvables est retirée de la réponse, et listée sous **Phrases qui n’ont pas pu être
  vérifiées**. Ne vous y fiez pas.
- **Vous voyez d’abord ce qui est envoyé, et ce que cela coûte.** Votre question et les douze passages les plus proches au maximum, au modèle que vous choisissez. Aucun titre, nom de fichier ou nom de projet ne les accompagne. Un modèle
  sur cet ordinateur n’envoie rien.
- **Le modèle peut dire que les passages ne répondent pas.** C’est son jugement sur ces passages. Cela ne veut pas dire que vos documents n’en parlent jamais : essayez d’autres mots, ou faites lire chaque document avec
  [Lesquels parlent de ma question ?](projects.md#lesquels-parlent-de-ma-question)
- **Copier la réponse** emporte les phrases, leurs passages, le document et la page de chacun, et quel modèle l’a écrite, et quand.

> La réponse ne s’appuie que sur les passages listés, pas sur tous vos documents, ni sur ce que sait le modèle. Elle n’est pas gardée avec le projet, et une nouvelle recherche ou un filtre changé la ferme : copiez-la si vous en avez besoin.

Depuis un terminal, `kalamu-cli projects` lance les mêmes recherches, avec le même index et les mêmes demandes d’accord : voyez [Chercher dans un projet](command-line-projects.md#chercher).
