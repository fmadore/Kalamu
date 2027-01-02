---
title: Analyser des textes, des entretiens et des registres
nav: Analyser
lede: Les mêmes questions posées à chaque document, avec des réponses dans des champs que vous définissez, à vérifier chacune à côté de sa source.
description: "Résumés, noms, thèmes avec des citations vérifiées mot pour mot, registres mis en tableau : posez les mêmes questions à chaque document avec Kalamu."
---

[English](../analyse.md)

Une analyse remplit la même fiche pour chaque document : un résumé, les personnes et les lieux cités,
la tonalité et ce qui la justifie, des thèmes tirés de votre propre liste. Chaque champ devient une
colonne dans un seul tableau pour tout le traitement. **Analyser des textes** lit les fichiers texte,
Word, LibreOffice, RTF, EPUB et HTML, les PDF, les images et les résultats de traitements précédents.

![Une analyse : les champs avec leurs réponses, à côté du document](../images/fr/analysis.png)
*Une analyse, champ par champ, avec le document dont elle est tirée.*

## Les analyses toutes prêtes

Dans Nouveau traitement, l’étape *Quelle analyse le modèle doit-il faire ?* les présente, avec une
phrase sur ce que fait chacune et les champs qu’elle remplit.

| Analyse | Ce qu’elle remplit |
| --- | --- |
| **Résumé et mots-clés** | Ce que dit chaque document, avec ses noms, ses chiffres et ses dates, et des mots-clés pour le retrouver |
| **Publication scientifique, sciences sociales** | La question, l’argument, la théorie, les méthodes, les données, le cas et les résultats d’un article, d’un chapitre ou d’un livre |
| **État de l’art : réponses avec leurs passages** | L’argument central, les sources employées ou seulement discutées, les résultats et de qui ils sont, les limites : chacun avec les passages qui le montrent, et leur page |
| **Personnes, lieux et organisations** | Les noms que donne chaque document, écrits comme dans le texte |
| **Tonalité du document** | S’il montre son sujet sous un jour favorable ou défavorable, la part d’opinion, et la raison de chaque réponse |
| **Description d’image et mots-clés** | Ce que montre une photographie, une affiche ou une carte, le texte qui y est écrit, et des mots-clés |
| **Parle-t-il de ma question ?** | Pertinent, en partie, non ou incertain, avec la raison et les passages qui le montrent : [à poser à tout un projet](projects.md#lesquels-parlent-de-ma-question) |
| **Annuaire ou liste** et **Registre**, une ligne par entrée | Une ligne pour chaque entrée de la page : [ci-dessous](#un-registre-ou-un-annuaire-en-tableau) |
| Six analyses d’un entretien | Les thèmes, les citations et davantage : [ci-dessous](#un-entretien) |

[Prompts prêts à l’emploi](https://kalamu.frederickmadore.com/guide/fr/ready-made-prompts.html) donne
le texte entier de chacune.

## Vos propres questions

Dans **Prompts**, copiez une analyse et changez ses champs, ou partez d’une analyse vide. Donnez un nom
à chaque champ, dites quelle sorte de réponse il attend (un texte, une liste, un choix dans votre
propre liste), et décrivez en une phrase ce qui doit s’y trouver. [Les champs d’une
analyse](prompts.md#les-champs-dune-analyse) les passe en revue.

Cochez **Demander une justification** partout où la réponse demande un jugement. La raison vous montre
si le modèle a lu le passage comme vous l’auriez lu.

### Des réponses avec les passages qui les montrent {#reponses-avec-passages}

Une justification est la parole du modèle. Pour une réponse dont vous comptez vous servir, demandez
plutôt celle du texte : choisissez **Réponse avec passages à l’appui** comme sorte de réponse. Le modèle
cite alors les mots sur lesquels repose sa réponse, et Kalamu les cherche dans le texte.

- Retrouvés, ils s’affichent sous la réponse, avec leur page, ou avec qui les a dits et quand.
- Introuvables, ils ne sont pas donnés comme ceux du texte, et une réponse qui n’en a plus aucun est mise
  à part.

Un passage retrouvé veut dire que ses mots sont dans le texte. Cela ne veut pas dire qu’ils appuient la
réponse : c’est à vous de le dire, dans [la relecture](review.md#verifier-une-analyse), où **Confirmer**
l’enregistre.

**État de l’art : réponses avec leurs passages** pose quatre questions de ce genre à une publication. Il
demande aussi ce qu’un résumé cache le mieux : si les auteurs ont travaillé sur une source ou ne font
qu’en parler, et si un résultat est le leur ou celui de quelqu’un d’autre. Un article qui débat des
sondages d’opinion, et repose sur quarante entretiens, est vite rangé parmi les sondages.

Une fois que plusieurs publications ont répondu, le **Tableau comparatif** du projet les place côte à
côte : voir [Comparer les documents côte à côte](projects.md#comparer-les-documents-cote-a-cote).

Seuls un texte ou une transcription peuvent être cités. Pour un scan, un PDF ou un enregistrement,
lisez-le d’abord en texte, vérifiez ce texte, puis choisissez **Utiliser ce texte dans un nouveau
traitement**. Nouveau traitement le dit au-dessus de **Lancer**, qui reste désactivé.

## Les textes longs

Ce que devient un long texte dépend de l’analyse.

**Une analyse qui cite le texte le lit en plusieurs parties** quand il est trop long pour le modèle :
celles d’un entretien, **Parle-t-il de ma question ?**, **État de l’art : réponses avec leurs passages**,
et les vôtres quand elles ont une **Réponse avec passages à l’appui**. Chaque partie reprend la fin de la
précédente, et une dernière demande rassemble leurs réponses. Le coût affiché avant le lancement compte
le tout. Si une partie ne peut pas être lue, la relecture en donne les pages ou les minutes, et propose
**Le relire**.

**Toute autre analyse envoie le texte en entier** : il doit donc tenir dans ce que le modèle lit d’un
coup. C’est bien plus qu’un article pour les modèles en ligne, et environ 11 000 mots pour les modèles
hors ligne Gemma 4. Nouveau traitement nomme un texte trop long, et **Lancer** reste désactivé tant que
vous n’avez pas choisi un autre modèle ou découpé le texte.

Même quand un long texte tient, une réponse sur son ensemble n’en garde que les grandes lignes. Une liste
s’arrête à sa limite, et ce qui est dit une seule fois, au milieu d’une thèse, peut manquer sans que rien
ne vous le dise. Découpez un livre par chapitres, ou demandez des passages.

## Un entretien

Transcrivez d’abord l’entretien, et vérifiez la transcription. Puis, dans sa relecture, choisissez
**Utiliser ce texte dans un nouveau traitement** et **Analyser cet entretien**.

![Analyser cet entretien : la question de recherche, le modèle, le coût estimé et vos propres thèmes](../images/fr/interview-dialog.png)
*Analyser cet entretien, avec Plus de choix ouvert : le modèle et vos propres thèmes.*

**Sur quoi porte votre recherche ?** attend une phrase ou deux, qui aident le modèle à voir ce qui
compte pour votre travail. Vous pouvez laisser la case vide. Cochez **Garder ce texte pour mes
prochains entretiens** pour le retrouver la fois suivante. Le modèle et le coût estimé tiennent sur
une ligne ; cliquez sur **Analyser**.

**Plus de choix** contient le reste. **Approche d’analyse** propose six lectures d’une même
transcription :

| Approche | Ce qu’elle cherche |
| --- | --- |
| **Thèmes et citations** | Un résumé, des thèmes, des mots-clés, des noms, et les passages à citer |
| **Termes locaux et alternance de codes** | Des termes, expressions et catégories gardés dans leur langue, et les moments où la personne change de langue |
| **Notes interactionnelles et réflexives** | Les hésitations, les esquives et les contradictions, la façon dont l’enquêteur a posé le cadre, les pistes laissées de côté |
| **Récit de vie et liens sociaux** | Une vie dans l’ordre, ses tournants, la famille et les institutions |
| **Discussion de groupe et consensus** | Ce qu’un groupe partage, ce qui le divise, qui n’est pas entendu |
| **Vérifier les identifiants indirects** | Ce qui permettrait encore de reconnaître une personne une fois les noms remplacés : une fonction, un lien de parenté, une date |

Sous **Vos propres thèmes ou votre guide d’entretien**, écrivez un thème par ligne, avec une définition
après un tiret s’il en faut une :

```text
Foncier — manière dont les parcelles sont transmises ou disputées
L’aide de la famille
Les tontines
```

La réponse dit alors si chaque thème vient de votre liste ou de l’entretien, et donne à part ceux de
votre liste que l’entretien n’aborde pas, au lieu de les appuyer sur des citations faibles. Pour que
chaque thème soit aussi lu à rebours, cochez **Inclure une contre-lecture (repère les tensions,
contre-exemples et silences pour chaque thème)**.

![L’analyse d’un entretien à côté de sa transcription : les thèmes, leur origine, et les citations avec locuteur et minutage](../images/fr/interview-review.png)
*Chaque thème dit s’il vient de votre guide, et chaque citation s’écoute là où elle est dite.*

[Vérifier une analyse](review.md#verifier-une-analyse) explique comment vérifier la réponse, citation
par citation. Les noms trouvés vont dans le [dictionnaire](dictionary.md) du projet. Pour lire
plusieurs entretiens les uns face aux autres, voyez [Thèmes, synthèse et mémos](themes.md).

À côté de la transcription, Kalamu écrit une note en Markdown (chaque citation avec qui parle et à quel
moment), un fichier JSON et deux tableaux pour Excel, aussi en CSV : les réponses, et une ligne par
citation, avec une colonne qui dit si vous l’avez ajoutée. Les formats choisis dans les Paramètres
sont écrits aussi.

Un long entretien est lu en plusieurs parties, puis le tout est rassemblé ; la fenêtre l’indique à côté
du coût. Si vous fermez la fenêtre sans lancer l’analyse, elle garde ce que vous avez écrit tant que
Kalamu reste ouvert. Depuis un terminal, `kalamu-cli interview` fait la même chose sur un traitement
terminé : voyez [Analyser un entretien](command-line-jobs.md#entretien).

## Un registre ou un annuaire en tableau

Un registre paroissial, un annuaire ou une liste de membres est déjà un tableau. **Registre, une ligne
par entrée** et **Annuaire ou liste, une ligne par entrée** lisent chaque page et en font une ligne par
entrée, dans les colonnes que vous définissez : date, nom, lieu ; ou nom, métier, adresse. Vous
vérifiez et corrigez chaque ligne à côté de sa page, puis vous exportez un seul tableau. Toute analyse
de votre main fait de même dès que vous cochez
[**Une ligne par entrée**](prompts.md#une-ligne-par-entrée) dans son prompt.

### Entrées sur deux pages {#entrees-sur-deux-pages}

Une entrée peut commencer au bas d’une page et finir en haut de la suivante. Un greffier peut écrire
« le 14 dudit mois » parce que le mois figure sur la page d’avant. Pour de tels registres, cochez
**Lire chaque page avec la page précédente**, sous **Entrées sur deux pages** dans Nouveau traitement.
Chaque page est alors envoyée avec la dernière entrée lue sur la page précédente.

Ce que cela change aux lignes :

- La fin d’une entrée est marquée *Suite de la dernière entrée de la page 3*. Si le modèle se trompe,
  **Pas une suite** retire cette marque, et **Marquer comme la suite de la page précédente** en ajoute
  une.
- Une valeur que la page laisse incomplète reste telle qu’elle est écrite. La valeur complète se place
  dessous, marquée *Déduit*, avec les mots d’où elle vient. Une déduction dont les mots sont
  introuvables est écartée, et la relecture dit combien l’ont été. La croix à côté de l’une d’elles la
  retire.
- Une ligne au-dessus du tableau dit avec quoi la page a été lue.

Ce que cela écrit :

- Dans le tableau, chaque colonne de texte reçoit une colonne `(inferred)`, puis viennent
  `inferred_from` (la colonne, la page et les mots) et `continues` (la page dont la ligne continue la
  dernière entrée).
- Un second tableau, terminé par `.joined.xlsx` ou `.joined.csv`, remet sur une seule ligne chaque
  entrée coupée par un changement de page, avec ses `pages` et `positions`. Un mot coupé en deux reste
  en deux morceaux. Le premier tableau garde chaque ligne à sa place sur la page.

Ce que cela coûte, et envoie :

- Environ 360 jetons de plus par page. Nouveau traitement indique ce que cela ajoute avant le
  lancement.
- Seule la lecture de cette entrée par le modèle est envoyée, jamais vos corrections, et rien d’un
  autre document.
- Les pages d’un document sont lues l’une après l’autre : un long registre prend donc plus de temps. En
  mode **Moins cher**, elles sont envoyées tout de suite, au prix habituel, car chaque page attend la
  réponse de celle d’avant.
- Une page relue après un échec n’entraîne la relecture de la suivante que si sa dernière entrée a
  changé. Une page déjà lue avec la même entrée avant elle ne coûte rien.

### Contrôler les lignes d’un registre avant l’export {#controles-de-registre}

Sous **Contrôles de registre**, sur la page d’un traitement de registre, vous pouvez attacher un **Jeu
de contrôles** facultatif pour repérer d’éventuelles anomalies avant l’export en tableur — sans rien
envoyer à un modèle et sans jamais modifier automatiquement une irrégularité historique :

- **Règles** : cellules obligatoires, valeurs autorisées, clés uniques par groupe (en conservant les
  identifiants littéraux tels que `001` et `1` distincts), suites numérotées avec groupes et seuils
  de réinitialisation explicites (par exemple une reprise à 1 chaque année ou par paroisse), et
  sous-totaux facultatifs avec groupe, unité et règle d’arrondi explicites.
- **Aperçu de la correspondance** : montre la correspondance entre les colonnes et votre schéma, si
  les contrôles portent sur les **Lignes d’origine (page par page)** ou les **Entrées logiques
  réunies (à travers les sauts de page)**, le nombre de pages non lues et le nombre de cellules
  portant une valeur déduite — en rappelant que les contrôles ne lisent que les valeurs littérales
  corrigées et ne remplacent jamais une cellule vide par zéro ni par une valeur déduite.
- **Relecture et décisions** : les anomalies ouvertes figurent dans **Contrôles de registre**, sur
  chaque page concernée de la relecture et dans **À vérifier**, en séparant les règles enfreintes
  des données incomplètes (pages non lues, clés vides ou nombres illisibles). Chaque morceau d’une
  entrée coupée par un saut de page renvoie vers sa page d’origine. Vous pouvez corriger les
  cellules, **Accepter tel qu’écrit** (avec une note obligatoire), **Reporter** ou **Rouvrir**.
  Relancer des contrôles inchangés conserve les acceptations ; modifier une valeur concernée, une
  continuation de page ou une règle rouvre l’anomalie correspondante.
- **Export** : **Exporter les anomalies…** écrit un rapport JSON accompagné de tableaux `.xlsx` et
  `.csv`. Les exports CSV, Excel et JSON habituels d’un traitement muni de contrôles écrivent aussi
  `.exceptions.csv` / `.exceptions.xlsx` à côté du tableau. Depuis un terminal, `kalamu-cli checks`
  exécute les mêmes contrôles : voir [Contrôles de registre (`checks`)](command-line-jobs.md#controles-de-registre).
