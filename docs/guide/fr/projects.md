---
title: Projets
lede: Un projet garde ensemble un corpus de sources et tout ce qui en a été tiré, quel que soit le traitement qui l’a produit.
description: Garder ensemble des documents et toutes leurs lectures, les trier selon votre question de recherche, et voir ce qu’il reste à vérifier.
---

[English](../projects.md)

Un projet contient des **documents**. Un document, c’est une source (un PDF, un dossier de photographies, un enregistrement) avec toutes les
transcriptions, extractions et analyses qui en ont été faites.

![Un projet : ses documents, avec ce qui a été lu de chacun](../../store/screenshots/windows/fr/02-project.png)
*Les documents d’un projet, chacun avec ses extractions, ses transcriptions et ses analyses.*

Autour des documents, un projet a ses propres [descriptions](describe-sources.md), sa [recherche](search.md), son
[dictionnaire](dictionary.md) et ses [thèmes](themes.md), et il dit [quel modèle le lit le
mieux](review.md#modeles-d-un-projet). Il s’[enregistre dans un seul fichier](project-files.md), pour l’emporter ou le partager.

Chaque projet dans la barre latérale et sur la page **Projets** dispose d’un menu **⋯** (ouvert aussi par clic droit, Contrôle-clic sur Mac ou Maj+F10) : **Renommer** change son nom sur place, **Archiver** (ou **Restaurer** lorsque les projets archivés sont affichés) le retire de la liste ou l’y ramène, **Enregistrer dans un fichier…** le regroupe en un fichier, et **Supprimer le projet** le supprime après confirmation. Rien n’est envoyé.

## Documents et collections

![Un nouveau projet encore sans documents : le bouton Ajouter des fichiers, le menu Ajouter, et à quoi sert chacun](../images/fr/empty-project.png)
*Un nouveau projet commence par demander ses documents : les autres sections se remplissent seules.*

### Y mettre des documents

- **Ajouter des fichiers** prend des fichiers, déjà lus ou non. Le menu **Ajouter**, à côté, propose **Ajouter un dossier**, [**Ajouter les nouveaux
  fichiers…**](#ajouter-ce-qui-est-nouveau) et [**Ajouter depuis une bibliothèque numérique
  (IIIF)**](prepare-files.md#un-volume-dune-bibliothèque-numérique), qui peut aussi reprendre la description que donne la bibliothèque.
- **Ajouter un traitement existant** fait entrer un travail déjà payé. Vous pouvez aussi faire glisser un traitement terminé de la barre latérale sur
  le projet, ou en cocher plusieurs dans **Tous les traitements** et choisir **Ajouter à un projet…**.

Un document porte le nom de son fichier. Un fichier enregistré depuis un site porte souvent le nom
de son adresse, comme `burkina-faso-une-attaque-a-djibo.pdf` : son document s’appelle alors *Burkina
faso une attaque a djibo*. **Renommer**, à côté du titre sur la page du document, lui donne le titre
que vous voulez.

### Ajouter ce qui est nouveau

Le dossier que vous avez ajouté continue souvent de grandir : les photographies de la visite suivante, les prochains enregistrements. Quand vous
ouvrez le projet, Kalamu regarde dans les dossiers d’où viennent ses documents, et une ligne au-dessus du tableau dit combien de nouveaux fichiers s’y
trouvent. Il n’ajoute rien de lui-même.

1. Choisissez **Ajouter les nouveaux fichiers…**, à côté de cette ligne ou dans le menu **Ajouter**. Les nouveaux fichiers sont listés dossier par
   dossier, tous cochés.
2. Décochez ceux dont vous ne voulez pas. Ils restent où ils sont et ne sont plus signalés comme nouveaux. **Afficher les fichiers laissés de côté**
   les montre, si vous changez d’avis.
3. Pour les lire aussitôt, choisissez **Ouvrir Nouveau traitement avec ces fichiers, réglé comme « … »**. La tâche, le modèle, le prompt et les réglages
   sont ceux du dernier traitement du projet sur de tels fichiers. Vous voyez l’estimation et cliquez sur **Lancer**, comme d’habitude.
4. Cliquez sur **Ajouter 5 fichiers**.

Ce que Kalamu liste, et où il regarde :

- **Un nouveau fichier** est un fichier que Kalamu sait lire et que le projet n’a pas. Kalamu reconnaît un fichier à son contenu : celui que vous avez
  renommé ou déplacé n’est pas listé. Ses propres résultats non plus, ni les fichiers qui étaient déjà là quand vous avez ajouté les autres : vous n’en
  vouliez pas alors.
- **Un dossier que vous avez ajouté** est parcouru avec ses sous-dossiers. Si vous avez ajouté des fichiers un par un, Kalamu ne regarde que les fichiers
  de leur dossier, et seulement si le projet en a la plupart : il laisse ainsi votre dossier *Téléchargements* tranquille.
- **Ne plus chercher ici**, **Chercher ici** et **Chercher dans un autre dossier…** changent cela pour un dossier.
- Quand Kalamu ne peut pas ouvrir un dossier, parce qu’il a été déplacé ou parce que le système ne l’y autorise pas (sur un Mac), **Indiquer où il
  est…** lui montre le chemin.

Kalamu regarde quand vous ouvrez le projet ou cette liste, pas entre les deux. Il n’envoie rien.

### Les ranger

Un document peut être dans plusieurs **collections**, et les **étiquettes** valent pour toutes. Cochez des documents et choisissez **Organiser** pour
les classer ou les étiqueter ensemble. Au-dessus du tableau, le champ de recherche, les filtres par étiquette ou par réponse et **Trier par** réduisent
la liste. **Effacer les filtres** la rétablit.

### Travailler sur plusieurs, ou sur un seul

Cochez des documents, et la barre au-dessus du tableau propose **Nouveau traitement avec ceux-ci** et **Exécuter une chaîne**. **Plus** contient
**Comparer avec un autre modèle**, **Ce qu’il faut vérifier**, **Lesquels parlent de ma question ?** et **Retirer du projet**.

Le **⋯** à côté d’un titre, ou un clic droit sur sa ligne (Contrôle-clic sur Mac), propose la même chose pour ce document seul. Retirer un document
demande confirmation. Votre fichier d’origine, les traitements et leurs résultats restent tous.

### Plusieurs lectures d’un même document

Un document lu deux fois garde ses deux lectures. Choisissez **Retenir** pour celle à laquelle vous vous fiez : la recherche, les analyses et les
exports l’utilisent alors. Une lecture plus récente ne prend jamais sa place d’elle-même. **Ouvrir la relecture**, sous le titre du document, ouvre la
lecture retenue, ou sinon celle que vous avez commencé à vérifier, et **Tous les résultats** les montre toutes. Pour une [Décision
rapide](quick-decision.md), le tableau des résultats propose **Voir les réponses** à côté de **Page du traitement** (sans colonne **Relu** ni bouton
**Retenir**), ouvrant la source en regard des réponses et des probabilités du modèle.

Pour essayer un modèle plus récent sur des documents déjà corrigés, cochez-les et choisissez **Comparer avec un autre modèle**. Seul le nouveau modèle
est payé. Il faut que leur texte ait été lu par un même traitement : [Comparer un traitement terminé avec un autre
modèle](review.md#comparer-un-traitement-termine) explique le reste.

## Lesquels parlent de ma question ?

Avant de lire de près quatre cents rapports, demandez à un modèle lesquels comptent pour vous.

![La question de recherche posée à dix documents, avec le modèle et le coût estimé](../images/fr/screening-dialog.png)
*La question, le nombre de documents à lire, et ce que cela devrait coûter.*

1. Cochez des documents déjà lus, ouvrez **Plus** et choisissez **Lesquels parlent de ma question ?**
2. Écrivez votre question de recherche en une phrase ou deux, comme vous la poseriez à un collègue.
3. Chaque document est classé comme pertinent, en partie pertinent, non pertinent ou incertain, avec la raison et les passages qui le montrent. Kalamu ne
   garde un passage que si ses mots se trouvent dans le document.
4. Filtrez le tableau par réponse, lisez les passages, et choisissez **Garder** ou **Écarter**. Votre décision est enregistrée sous forme d’étiquette. La
   réponse du modèle reste à côté, inchangée.

![Les documents du projet filtrés sur les pertinents, chacun avec sa raison et ses passages](../../store/screenshots/windows/fr/07-screening.png)
*Les réponses dans le tableau : la réponse de chaque document, sa raison, et les passages retrouvés dans son texte.*

Par la suite :

- **De nouveaux documents.** **Poser cette question aux nouveaux documents** ne lit que ce qui a été ajouté depuis. Un document qui a une lecture plus
  récente est proposé de nouveau lui aussi.
- **Un prompt modifié.** Les nouvelles réponses sont gardées à part des anciennes, et le filtre montre les deux séries, avec la date où chacune a été posée
  la première fois.
- **Une trace.** **Exporter tout le tableau** écrit un tableur qui dit quel traitement et quelle version du prompt ont donné chaque réponse.

Pour des fichiers hors d’un projet, la même question se trouve dans Nouveau traitement : choisissez **Analyser des textes**, puis **Parle-t-il de ma
question ?** Pour trier des enregistrements ou des images selon plusieurs questions fermées à la fois, voyez [Décision rapide](quick-decision.md).

## Continuer avec ce que vous avez gardé {#continuer-avec-ce-que-vous-avez-garde}

Sur quatre cents rapports, vous en avez gardé soixante. Confiez-les maintenant à une [configuration
enregistrée](workflows.md#les-configurations-des-réglages-à-reprendre), une analyse par exemple. Kalamu montre ce qu’elle lira avant que rien ne soit
créé ni envoyé, et garde la trace de ce qui a continué. Vous pourrez recommencer le mois prochain, ou montrer à un collègue exactement ce qui a été lu, et
sur la décision de qui.

![La sélection vérifiée : la configuration enregistrée, le nombre de documents gardés, écartés et sans décision, et la liste de ceux à lire](../images/fr/reviewed-selection.png)
*L’origine de la décision pour chaque document, la réponse du modèle, et ce qui sera lu.*

1. Ouvrez **Sélection vérifiée**, dans le panneau latéral du projet. Elle y figure dès qu’un document est gardé ou écarté.
2. Choisissez une **Configuration enregistrée**, puis, sous **Documents de**, tout le projet ou une collection.
3. Ouvrez les listes en dessous. Chaque document se trouve dans l’une d’elles :

| Liste | Ce qu’elle contient |
| --- | --- |
| **À lire** | Les documents qui continuent, chacun avec ce qui en est lu : le texte d’une de ses lectures, tel que vous l’avez corrigé, ou son propre fichier. Les pages en échec sont nommées |
| **Gardés, lus plusieurs fois : choisissez une lecture** | Kalamu ne choisit pas à votre place. **Utiliser cette lecture** en fait la lecture retenue pour ce document |
| **Gardés, mais impossibles à lire** | Chacun avec la raison : pas encore de texte, un fichier déplacé, un texte trop long pour le modèle |
| **Gardés, déjà lus par cette configuration** | Une sélection antérieure lui a confié le même texte. Il n’est ni relu ni payé de nouveau, sauf si vous cochez **Les relire** |
| **Sans décision** | Vous ne l’avez ni gardé ni écarté. Ce que le modèle a répondu est une suggestion, et ne fait rien avancer |
| **Écartés** | Ceux-là restent de côté |

Chaque ligne dit si vous avez décidé *à la main* ou *par les seuils* d’une [décision rapide](quick-decision.md#trier-et-decider), et à côté ce que le
modèle a répondu. **Modifié depuis cette réponse** signale un document dont vous avez corrigé le texte, ou dont le fichier a été remplacé, après que le
modèle l’a vu. Vous pouvez encore, ici, **Garder** un document ou en **Écarter** un autre.

4. Lisez **Avant de lancer** : le coût estimé, où vont les textes, et combien de ces documents quittent votre ordinateur pour la première fois. Si des
   documents gardés ne peuvent pas suivre, réglez leur cas, ou cochez la case qui permet de continuer sans eux.
5. Cliquez sur **Continuer avec 58 documents**. Le traitement est lancé, rattaché au projet.

Si quelque chose a changé pendant votre lecture (une étiquette, une correction, la configuration), rien n’est lancé. Kalamu montre la sélection telle qu’elle
est à présent, et vous attend de nouveau. Rien ne part non plus de lui-même quand vous gardez ou écartez un document.

**Le mois prochain.** Ajoutez les nouveaux documents, décidez de leur sort, et ouvrez la même page. Elle dit combien ont été ajoutés, ont changé ou ne
continuent plus depuis la dernière sélection, et ne fait lire que ce qui est nouveau. Le traitement antérieur et vos corrections restent tels quels.

**La trace.** **Ce qui a continué auparavant** liste chaque sélection telle qu’elle était ce jour-là : une étiquette changée plus tard n’y change rien.
**Exporter…** l’écrit dans un fichier JSON, accompagné d’un classeur Excel et d’un CSV : une ligne par document, avec votre décision, la réponse du modèle,
le texte qui a été lu et le traitement qui l’a lu. La page du traitement y ramène par **Voir la sélection**.

Regarder une sélection n’envoie rien et ne coûte rien. Le traitement envoie et coûte ce que prévoit sa configuration.

## Comparer les documents côte à côte {#comparer-les-documents-cote-a-cote}

Soixante publications ont répondu aux mêmes questions. **Tableau comparatif**, dans le panneau latéral du projet, place les réponses côte à côte : une ligne
par document, une colonne par question. C’est le tableau à partir duquel on écrit un état de l’art, et ici chaque réponse ramène aux mots de l’auteur.
L’ouvrir n’envoie rien et ne coûte rien.

![Le tableau comparatif : les documents, ce que chacun est devenu, leurs réponses en colonnes, et une réponse ouverte avec ses passages](../images/fr/comparison-table.png)
*Une réponse ouverte sous sa ligne, avec les passages sur lesquels elle repose.*

1. Ouvrez **Tableau comparatif**. Il y figure dès qu’une analyse a lu un document du projet :
   [**État de l’art : réponses avec leurs passages**](analyse.md#reponses-avec-passages), ou n’importe quelle autre, les vôtres comprises.
2. Les documents que vous avez gardés viennent d’abord. Les listes au-dessus du tableau en choisissent d’autres, par collection, par décision ou par
   étiquette. **Analyses comparées** place plusieurs analyses côte à côte.
3. Cliquez sur une réponse pour la lire en entier, avec ses passages. **Voir dans le texte** ouvre la relecture à ce passage, et **Retour** ramène au tableau
   tel que vous l’avez laissé.
4. Cherchez ce qu’il vous faut : un mot, un auteur, une réponse choisie sous **Avec la réponse…**. **Colonnes** masque celles dont vous n’avez pas besoin.

Deux réponses demandées dans une même colonne sont cherchées dans une seule et même entrée. *Archives* avec *Employée par les auteurs* trouve les travaux
dont les auteurs sont allés aux archives, pas ceux qui ne font que les mentionner.

### Ce que chaque document est devenu

La colonne **Lecture** le dit. Cochez l’une de ces mentions au-dessus du tableau pour ne voir que les documents qui la portent :

| Il est écrit | Ce que cela veut dire |
| --- | --- |
| **Lecture à choisir** | Le document a été lu plusieurs fois. **Retenir** choisit la lecture qui compte dans tout le projet. **Plusieurs lectures**, au-dessus du tableau, prend le même modèle ou la même version du prompt pour tous |
| **Non lu**, **En attente**, **En échec** | Cette analyse n’a pas de réponses pour lui |
| **Texte incomplet** | Il manque des pages au texte qui a été lu, et la ligne les nomme |
| **Source modifiée** | Vous avez corrigé le texte, ou remplacé le fichier, depuis la lecture |
| **Prompt antérieur** | Il a été lu avant que vous changiez le prompt. Une question qui n’y était pas encore porte **Non demandé** |
| **Non relu**, **Relu** | Si vous avez marqué ses réponses comme relues |

**Sans réponse** n’est pas un résultat. Ce que le modèle n’a pas vu peut se trouver dans le texte. Lisez-le avant d’écrire qu’un auteur ne dit rien d’un sujet.

**Lire ces 3 documents…** emmène les documents qui restent à lire, et ceux qui ont changé, vers la [sélection
vérifiée](#continuer-avec-ce-que-vous-avez-garde), avec la configuration qui pose les mêmes questions. Vous voyez ce qui sera lu et ce que cela coûte avant
tout envoi. Les lectures antérieures restent.

### Vos notes, et les fichiers

**Ajouter un mémo**, sous un titre, garde ce que vous pensez d’un travail. Il reste à part des réponses.

**Exporter** écrit ce que montre le tableau, dans un classeur Excel accompagné d’un CSV ([chaque colonne](../../formats.md#the-comparison-table), en anglais) :

- **Tableau comparatif…** : une ligne par document, avec sa clé de citation.
- **Passages à l’appui…** : une ligne par passage, avec sa page.
- **Avec le profil « … »…** : les documents, dans les colonnes d’un de vos [profils d’export](describe-sources.md#exporter-les-descriptions).

Les deux premiers donnent à chaque document le même `document_id`. Reliez-les par lui, et non par la clé de citation, qui peut manquer ou servir deux fois.

## Garder un projet sur cet ordinateur

Certains documents ne doivent pas quitter votre ordinateur : des entretiens dont la confidentialité a été promise, des archives qu’un comité d’éthique
encadre. Ouvrez **Projet**, en haut, et choisissez **Garder sur cet ordinateur**. C’est immédiat et ne coûte rien.

Dès lors, seuls des moteurs sur cet ordinateur lisent les documents du projet : Tesseract, Whisper, les modèles téléchargés dans **Paramètres › Modèles hors
ligne**, et un serveur à vous qui tourne sur cet ordinateur. Le service d’une entreprise (Gemini, OpenAI, Anthropic Claude, Mistral) est refusé. Un serveur
ailleurs sur le réseau, y compris celui d’une université, l’est aussi.

- **Cela se voit.** L’en-tête du projet et sa carte portent **Sur cet ordinateur seulement**.
- **Rien d’autre n’est proposé.** Nouveau traitement, la question ci-dessus, la relecture, le dictionnaire et la recherche par le sens ne montrent que des
  moteurs sur cet ordinateur, et disent pourquoi.
- **Pas de détour possible.** Quoi qu’on choisisse, Kalamu refuse un travail qui enverrait ailleurs un document du projet : un traitement lancé, repris ou
  relancé, une chaîne de traitement, un passage redemandé dans la relecture. Il reconnaît un document à son contenu : le même fichier sous un autre nom, ajouté
  depuis un autre dossier, est refusé lui aussi. Les images d’un document qui en réunit plusieurs le sont également,
  chacune seule ou dans un autre ordre.
- **Ses documents sont gardés dans vos autres projets aussi.** Quand un document de ce projet est aussi dans un autre, cet autre projet ne peut pas
  l’envoyer non plus, ni ce qui en a été lu : une synthèse entre plusieurs entretiens, une réponse rédigée à partir des passages trouvés, des noms
  proposés pour le dictionnaire ou la recherche par le sens. Kalamu nomme le document et dit quel projet le garde.
- **Ce qui est en cours s’arrête.** Un traitement en train d’envoyer les documents du projet se met en pause, et la préparation de la recherche par le sens
  s’arrête. Ce qui était déjà parti ne peut pas être rappelé : les réponses reçues sont conservées.
- **C’est consigné.** Le `provenance.json` de chaque résultat dit que le projet était gardé, et depuis quand. Un projet enregistré dans un fichier s’ouvre
  gardé sur un autre ordinateur aussi.

Ce qui a été lu avant reste tel quel. Un lien YouTube ne peut pas être lu dans un tel projet, car seul Gemini les lit.

**Lever le verrou**, également sous **Projet**, demande d’abord confirmation, et rappelle que les documents pourraient alors être envoyés.

## La chronologie

**Chronologie**, dans le panneau latéral du projet, place les documents selon la date de leur description. On y voit où le fonds est dense, et où il a des
lacunes.

- **Barres** compte par année ou par décennie. Pointez une barre pour lire son nombre ; cliquez dessus pour lister ses documents.
- Une barre plus claire est une date incertaine (*vers 1912*, *1912 ?*, *[1912]*). Un document daté sur une période plus longue (*1950-1964*) est un trait
  sous les barres, compté dans aucune.
- **Sans date** et **Date non lue** listent les autres. Kalamu lit les dates en français ou en anglais, en chiffres ou en lettres (*3 mai 1957*, *années
  1950*, *XIXe siècle*), et n’en devine jamais.
- **Ajouter une collection** et **Ajouter une étiquette** comparent jusqu’à cinq groupes sur les mêmes années et à la même échelle. **Part de chaque
  groupe** rend comparables des groupes de tailles différentes.
- **Voir ces documents sur la chronologie**, dans la recherche, ajoute les documents qui contiennent un mot.
- **Exporter les nombres…** les écrit dans un classeur Excel accompagné d’un CSV.

Les dates viennent des [descriptions](describe-sources.md), qu’un fichier Zotero peut remplir pour beaucoup de documents à la fois.

## Ce qu’il faut vérifier {#ce-quil-faut-verifier}

**À vérifier** rassemble en une seule liste, pour tout le projet, les pages et les réponses qui ont besoin de vous. Sous **Afficher**, choisissez les
motifs :

| Motif | Ce qu’il veut dire |
| --- | --- |
| **En échec** | La page n’a pas pu être lue. **Ouvrir le traitement** mène au bouton qui essaie de nouveau |
| **Tronqué** | La réponse s’est arrêtée trop tôt : la fin manque peut-être |
| **Minutes sans paroles** | Une transcription n’a aucun mot pendant une minute ou plus : l’enregistrement est silencieux à cet endroit, ou le modèle a laissé de côté ce qui s’y dit |
| **Passages à vérifier** | Une analyse qui cite son texte a donné des réponses qu’aucun passage n’appuie, ou un passage qui figure à plusieurs endroits ([Vérifier une analyse](review.md#verifier-une-analyse)) |
| **Références à vérifier** | Une page de bibliographie contient une référence qui mérite un coup d’œil ([Vérifier les références](references.md#verifier-les-references)) |
| **Traduction à vérifier** | Une page d’une traduction a un passage à relire avec son original ([Les passages à relire](correct.md#passages-a-relire)) |
| **Les modèles divergent** | Deux modèles ont lu la page différemment |
| **Source modifiée** | Une analyse a lu un texte que vous avez corrigé depuis |
| **Non relu** | Personne ne l’a encore marqué comme relu |

Chaque ligne ouvre sa relecture à la bonne page, et **Retour à la liste** vous ramène où vous étiez. **Mettre de côté** réserve une page pour plus tard, avec
une note pour vous : *demander à l’archiviste*, *comparer avec le registre de 1932*. Les décisions rapides ne figurent pas dans cette liste, car elles
n’ont pas de texte à marquer comme relu : consultez-les dans le tableau **Réponses** ou dans **Trier et décider** sur la page du traitement, ou depuis
**Voir les réponses** sur la page du document. La liste n’envoie rien et ne coûte rien.

### Relire un échantillon

Personne ne lit deux fois dix mille pages. **Tirer au hasard** prend autant de pages que vous voulez en relire parmi celles que rien ne signale, et montre
ainsi comment le reste a été lu. Les pages signalées ne peuvent pas le montrer : elles ont été retenues parce que quelque chose n’allait pas.

Kalamu donne au tirage un **numéro**. Le même numéro tire les mêmes pages dans les mêmes documents : un collègue peut donc vérifier votre travail, et un article
le citer. **Exporter la liste** en garde la trace : quelles pages ont été tirées, et combien ont été relues.

Depuis un terminal, `kalamu-cli projects` range les projets, les documents, les collections et les étiquettes : voyez [Les projets en ligne de
commande](command-line-projects.md#projets-et-documents).
