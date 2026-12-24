---
title: Projets
lede: Un projet garde ensemble un corpus de sources et tout ce qui en a été tiré, quel que soit le traitement qui l’a produit.
description: Garder ensemble des documents et toutes leurs lectures, les trier selon votre question de recherche, garder un projet sur votre ordinateur ou le partager.
---

[English](../projects.md)

![Un projet : ses documents, avec ce qui a été lu de chacun](../../store/screenshots/windows/fr/02-project.png)
*Les documents d’un projet, chacun avec ses extractions, ses transcriptions et ses analyses.*

## Documents et collections

Un projet contient des **documents**. Un document, c’est une source (un PDF, un dossier de
photographies, un enregistrement) avec toutes les transcriptions, extractions et analyses qui en
ont été faites.

![Un nouveau projet encore sans documents : Ajouter des fichiers, Ajouter un dossier et Ajouter un traitement existant](../images/fr/empty-project.png)
*Un nouveau projet commence par demander ses documents : les autres sections se remplissent seules.*

- Ajoutez des fichiers avant de les faire lire (**Ajouter des fichiers**), ou ouvrez **Ajouter**
  à côté pour choisir **Ajouter un dossier** ou **Ajouter un traitement existant** pour des
  traitements que vous avez déjà lancés : rien n’est payé une seconde fois. Vous pouvez aussi
  faire glisser un traitement terminé de la barre latérale sur un projet.
  Pour ajouter un seul traitement, ouvrez son menu **⋯** ou faites un clic droit dessus
  (Contrôle-clic sur Mac). Vérifiez son nom en haut du menu et choisissez un projet sous
  **Ajouter à un projet**. Le menu ne concerne que ce traitement. Pour en ajouter plusieurs,
  cochez leurs lignes dans **Tous les traitements** et utilisez **Ajouter à un projet…**
  au-dessus du tableau. Les deux listes excluent les projets archivés. L’ajout n’envoie rien
  à un modèle et ne coûte rien. [En ligne de commande](command-line-projects.md#traitements-lies),
  passez à `kalamu-cli projects link` le projet et les identifiants des traitements.
- Sous **Ajouter**, **Ajouter depuis une bibliothèque numérique (IIIF)** lit un volume numérisé depuis son manifeste
  IIIF, comme dans [Nouveau traitement](first-job.md), et
  l’ajoute comme un seul document. La fenêtre propose aussi la description du manifeste (dépôt,
  cote, auteur ou producteur, date, droits et adresse du manifeste), en indiquant l’origine de
  chaque valeur dans le manifeste : décochez ce que vous ne voulez pas. Les valeurs cochées ne
  remplissent que les parties de la description du document que vous avez laissées vides. Le
  téléchargement est permis dans un projet gardé sur cet ordinateur : il n’envoie aucun des
  documents du projet, et le volume, une fois ajouté, n’est lu que par des moteurs de cet
  ordinateur.
- Rangez les documents dans des **collections** ; un même document peut être dans plusieurs. Les
  **étiquettes**, elles, valent pour toutes les collections. Utilisez le champ de recherche, les
  filtres d’étiquette ou de réponse et **Trier par** au-dessus du tableau pour restreindre la
  liste, et **Effacer les filtres** pour réinitialiser les filtres actifs. Pour classer plusieurs
  documents à la fois, cochez-les et choisissez **Organiser** au-dessus du tableau pour les
  ajouter à une collection, les retirer de la collection courante, ou ajouter et retirer des
  étiquettes.
- **Lancez un traitement sur une sélection** : cochez quelques documents et choisissez **Nouveau
  traitement avec ceux-ci** ou **Exécuter une chaîne** au-dessus du tableau. Ouvrez **Plus** à
  côté pour **Comparer avec un autre modèle**, **Ce qu’il faut vérifier**, **Lesquels parlent de
  ma question ?** ou **Retirer du projet** (qui les retire du projet tout en conservant vos
  fichiers, vos traitements et leurs résultats).
- **Pour agir sur un seul document**, cliquez sur **⋯** à côté de son titre ou faites un clic
  droit sur la ligne (Contrôle-clic sur Mac). Au clavier, placez-vous sur le titre ou sur
  **⋯** et appuyez sur `Maj+F10` ou sur la touche de menu. La commande concerne uniquement le
  document nommé en haut du menu, même si d’autres lignes sont cochées.
  - **Ouvrir le document** et **Ce qu’il faut vérifier** permettent de consulter le document
    et les points à vérifier sans envoi ni frais.
  - **Nouveau traitement** et **Exécuter une chaîne** ouvrent les réglages. Vous décidez
    ensuite de lancer le travail. Ces commandes sont indisponibles pour un fichier
    introuvable ou un lien YouTube.
  - **Retirer du projet** demande confirmation. Le fichier d’origine, les traitements et leurs
    résultats sont conservés. Le retrait est local et gratuit.
- **Demandez quels documents parlent de votre question** : cochez des documents déjà lus, ouvrez
  **Plus** au-dessus du tableau et choisissez **Lesquels parlent de ma question ?**, puis écrivez
  votre question de recherche (si
  vous fermez la fenêtre sans lancer le traitement, Kalamu conserve votre question jusqu’à sa
  prochaine ouverture). Chaque document est classé comme pertinent, en partie pertinent, non
  pertinent ou incertain, avec une justification et les passages exacts retrouvés dans le texte
  avec leur numéro de page. Filtrez le tableau par réponse, vérifiez les passages, puis cliquez
  sur **Garder** ou **Écarter** : votre décision est enregistrée sous forme d’étiquette tandis
  que la réponse du modèle reste intacte.

  L’étiquette s’affiche dans la langue de l’interface (*Gardé* ou *Écarté* en français, *Kept*
  ou *Set aside* en anglais), et votre décision est conservée si vous changez de langue dans les
  Paramètres ou si un collègue ouvre votre fichier de projet dans l’autre langue. Un document
  portant les deux étiquettes affiche **Gardé et écarté : à trancher** à côté des boutons ;
  cliquer sur **Garder** ou **Écarter** tranche et ne laisse qu’une étiquette. **Exporter tout le
  tableau** crée un tableur dont les colonnes `job_id` et `prompt_fingerprint` indiquent quel
  traitement et quelle version du prompt ont produit chaque réponse. Si vous ajoutez des
  documents par la suite, **Poser cette question aux nouveaux documents** n’analyse que ceux-là.
  Un document relu depuis (une autre lecture préférée, ou un fichier texte corrigé par un modèle)
  est signalé aussi : sa réponse porte sur le texte d’avant, et le bouton devient **Leur poser
  cette question**, qui le relit avec les autres ; sa nouvelle réponse remplace l’ancienne dans
  le tableau. Une correction faite à la main dans la même lecture ne compte pas.
  Si le prompt a été modifié depuis la première interrogation, Kalamu range les nouvelles
  réponses à part et affiche les deux séries dans le filtre avec la mention « posée la première
  fois le » suivie de la date.

  La même lecture se trouve dans Nouveau traitement, pour des fichiers hors d’un projet : dans
  **Analyser des textes**, choisissez **Parle-t-il de ma question ?** et écrivez la question
  dans **Votre question de recherche**, en dessous. **Lancer** attend la question. Chaque
  modèle comparé reçoit la même.
- Sur la fiche du document, vérifiez la tâche et le modèle sous le titre, puis cliquez sur
  **Ouvrir la relecture**. Kalamu propose d’abord le résultat retenu, puis une lecture dont
  vous avez relu des pages. Si plusieurs lectures conviennent, utilisez **Choisir une lecture**.
  **Tous les résultats** mène à la liste complète. Ouvrir une lecture enregistrée ne coûte
  rien, n’envoie rien et ne change pas votre choix. Le texte reste accessible même si
  l’original est introuvable.
- Quand un document a été lu plusieurs fois, choisissez le résultat auquel vous vous fiez avec
  **Retenir**. La recherche, les exports et les analyses utilisent alors celui-là.
- **Comparez une sélection avec un autre modèle** : cochez des documents, ouvrez **Plus**
  au-dessus du tableau et choisissez **Comparer avec un autre modèle**. Cela fonctionne quand leur
  texte (le résultat retenu, ou le seul) a été lu par un même traitement : la comparaison est
  faite à partir de ce traitement, sur les documents cochés, comme depuis la page du traitement
  ([Comparer un traitement terminé avec un autre modèle](review.md#comparer-un-traitement-termine)).
  Seul le nouveau modèle reçoit les documents et est payé. Quand les documents ont été lus par
  des traitements différents, lus plusieurs fois sans résultat retenu, ou pas encore lus en
  texte, l’entrée reste dans **Plus**, estompée, et dit pourquoi quand vous la pointez ou
  l’activez.

![La question de recherche posée à dix documents, avec le modèle et le coût estimé](../images/fr/screening-dialog.png)
*Lesquels parlent de ma question ? La question, le nombre de documents à lire, et ce que cela devrait coûter.*

![Les documents du projet filtrés sur les pertinents, chacun avec sa raison et ses passages](../../store/screenshots/windows/fr/07-screening.png)
*Les réponses dans le tableau : la réponse de chaque document, sa raison, et les passages retrouvés dans son texte.*

Depuis un terminal, `kalamu-cli projects` range les projets, leurs documents, collections et
étiquettes avec le même code : voyez [Les projets en ligne de
commande](command-line-projects.md#projets-et-documents).

## Garder un projet sur cet ordinateur

Pour des documents qui ne doivent pas quitter votre ordinateur (des entretiens dont la
confidentialité a été promise, des archives qu’un comité d’éthique encadre), ouvrez **Projet** en
haut du projet et choisissez **Garder sur cet ordinateur**. C’est immédiat et ne coûte rien. Dès lors, les
documents du projet ne sont lus que par des moteurs sur cet ordinateur : Tesseract, Whisper, les
modèles de vision et de langue téléchargés dans **Paramètres › Modèles hors ligne**, et un serveur à vous
à une adresse de cet ordinateur (`localhost`). Le service d’une entreprise (Gemini, OpenAI,
Anthropic Claude, Mistral) et un serveur ailleurs sur le réseau, y compris celui d’une
université, sont refusés.

- L’en-tête du projet et sa carte dans la liste des projets portent **Sur cet ordinateur
  seulement**, et un avis sous le titre du projet indique depuis quand il est gardé.
- Nouveau traitement ouvert depuis le projet, **Lesquels parlent de ma question ?**, les
  propositions du dictionnaire et la recherche par le sens ne proposent que des moteurs sur cet
  ordinateur. La relecture aussi, quand vous demandez à un modèle de corriger un passage ou de
  relire une zone, la page d’un échantillon, pour la suite de l’échantillon, et **Comparer avec
  un autre modèle**, depuis la page d’un traitement ou une sélection : elles indiquent
  *Le projet « … » est gardé sur cet ordinateur : seuls
  les moteurs sur cet ordinateur sont proposés.*, et, quand aucun ne peut le faire, elles le
  disent au lieu de proposer un modèle. Une chaîne de traitement lancée depuis le projet dont une
  étape envoie ailleurs ne peut pas y être lancée : modifiez ses étapes pour des moteurs sur cet
  ordinateur.
- Il en va de même si vous ajoutez des fichiers du projet à Nouveau traitement depuis leur
  dossier, ou si vous utilisez un texte lu à partir d’eux : Nouveau traitement indique *Ces
  fichiers sont des documents de « … », un projet gardé sur cet ordinateur, ou des textes lus à
  partir d’eux : seuls les moteurs sur cet ordinateur sont proposés.*, et une chaîne de traitement
  à laquelle on les donne ne peut pas être lancée avec des étapes qui envoient ailleurs.
- Quoi qu’on choisisse, Kalamu refuse ce qui enverrait ailleurs les documents d’un projet gardé,
  et le dit : un traitement lancé, repris ou relancé, une chaîne de traitement, un passage ou une
  zone redemandés dans la relecture, la suite d’un échantillon. Il reconnaît aussi un document
  au contenu de son fichier : le même fichier ajouté à Nouveau traitement depuis ailleurs, ou
  sous un autre nom, est refusé lui aussi. Un traitement mêlant les documents d’un projet gardé
  et ceux d’un autre projet est refusé. Rien n’est envoyé quand Kalamu refuse.
- Ce qui a été lu avant que le projet soit gardé reste tel quel. Un traitement ajouté au projet
  ensuite ne peut plus rien envoyer une fois dans le projet.
- Un lien YouTube dans un projet gardé ne peut pas être lu, car seul Gemini les lit.
- Le `provenance.json` de chaque résultat indique que son projet était gardé, et depuis quand.
  Un projet enregistré dans un fichier s’ouvre gardé sur un autre ordinateur.

**Lever le verrou** (également sous **Projet**) demande d’abord confirmation, et rappelle que les documents pourraient alors
être envoyés au service d’une entreprise ou à un serveur du réseau dès qu’un modèle y est
choisi.

## Enregistrer un projet dans un fichier

Sous **Projet**, **Enregistrer dans un fichier…** écrit tout le projet dans un seul fichier qui finit par
`.kalamu` : pour l’ouvrir sur un nouvel ordinateur, le confier à un collègue qui vérifie avec
vous, ou en garder une copie en lieu sûr. Le fichier contient le texte lu dans vos documents,
vos corrections, ce que vous avez marqué comme vérifié, les étiquettes, les descriptions et le
dictionnaire, ainsi que la façon dont vous avez tourné, recadré ou partagé vos photos avec
**Tourner ou recadrer…**. Il ne contient jamais vos clés d’API. Vos numérisations et vos enregistrements
n’y sont pas, sauf si vous cochez **Inclure les fichiers d’origine (numérisations,
enregistrements)** ; Kalamu indique la taille du fichier avant de l’écrire.

![Enregistrer ce projet dans un fichier : ce que le fichier contient, ce qu’il ne contient jamais, et sa taille](../images/fr/project-file.png)
*Ce qui entre dans un fichier de projet, et ce qui n’y entre jamais.*

Avant de terminer le fichier, Kalamu vérifie chaque fichier qu’il y met en le comparant à
l’empreinte prise au moment de sa lecture. Quand une analyse, une traduction ou une correction
a lu le texte corrigé d’un résultat précédent, Kalamu a gardé ce texte tel qu’il était alors ;
si l’un de ces textes ne se trouve plus dans le dossier de données de Kalamu, ou s’il a été
modifié depuis, l’enregistrement s’arrête et indique le document et le traitement concernés.
Rien n’est alors écrit : un fichier que vous aviez enregistré auparavant sous le même nom reste
tel quel. Un fichier d’origine introuvable ou modifié est laissé de côté, et la
fenêtre indique combien. Une fois le fichier écrit, et avant qu’il prenne son nom, Kalamu le
relit et le vérifie, comme le fait **Vérifier un fichier de projet…** : l’enregistrement se
termine par « Le projet est enregistré dans … et vérifié : tout ce qu’il contient peut être
ouvert. » Un fichier qui ne passe pas la vérification n’est pas gardé, l’enregistrement indique
qu’il n’a pas pu être écrit, et un fichier enregistré auparavant sous le même nom reste tel
quel.

### Vérifier un fichier de projet

Avant de compter sur un fichier de projet comme seule copie de votre travail, ou avant de passer
à un nouvel ordinateur, choisissez **Vérifier un fichier de projet…** dans la liste des projets,
puis le fichier. Kalamu le lit sur votre ordinateur, sans l’ouvrir comme projet : rien n’est
envoyé, rien n’est modifié et aucun projet n’est ajouté. Il donne d’abord un avis court, par
exemple « Ce fichier est complet : tout ce qu’il contient peut être ouvert. », puis indique :

- quelle version de Kalamu l’a enregistré, et combien de documents et de traitements il
  contient ;
- si chaque texte corrigé lu par les traitements s’y trouve, intact ; un fichier enregistré par
  Kalamu 1.10.0 peut en manquer un, et la vérification le nomme avec les traitements qui l’ont
  lu ;
- combien de fichiers d’origine s’y trouvent, intacts, s’il a été enregistré sans eux, et
  combien n’ont pas pu y être mis ;
- quels documents s’afficheront comme **Fichier introuvable** sur un autre ordinateur, parce que
  leurs fichiers n’y sont pas ;
- quels fichiers d’origine prendraient un autre nom sur cet ordinateur, parce que le système
  refuse leur nom tel quel ou qu’un autre fichier le porte déjà.

Si une partie du fichier ne correspond plus à ce qui a été enregistré (une copie interrompue, un
disque abîmé), la vérification indique « Ce fichier est abîmé » et nomme cette partie :
demandez-le de nouveau, ou enregistrez-le de nouveau. Un fichier enregistré par une
version plus récente de Kalamu est refusé, comme à l’ouverture.

### Ouvrir un fichier de projet

Sur l’autre ordinateur (Windows, macOS ou Linux), choisissez **Ouvrir un fichier de projet…** dans la
liste des projets. Il s’ouvre comme un nouveau projet, à côté des autres : rien de ce que
vous avez déjà n’est modifié. Quand le fichier contient les fichiers originaux, Kalamu les
copie dans son dossier de données, dans un dossier propre au nouveau projet. **Supprimer le
projet** (au bas du menu **Projet**) les supprime avec lui, et le dit avant que vous confirmiez ; les traitements apportés
par le fichier gardent leurs résultats et indiquent ces fichiers comme manquants. Les fichiers
que vous gardez ailleurs ne sont jamais touchés.

La façon dont les photos ont été tournées, recadrées ou partagées vient avec le projet : les
prochains traitements les lisent préparées comme avant, et le message affiché après l’ouverture
indique combien de pages en ont apporté. Si cet ordinateur avait déjà préparé l’une de ces photos
à sa façon, sa propre préparation est gardée et celle du fichier laissée de côté : rien de ce que
vous avez préparé ici n’est modifié.

Toute personne qui a le fichier peut lire tout ce qu’il contient : prenez-en soin comme des
documents eux-mêmes. Un fichier enregistré par Kalamu 1.10.0 peut ne pas contenir un texte corrigé
lu par une analyse, une traduction ou une correction : il s’ouvre quand même, et le message
affiché après l’ouverture indique chaque texte manquant et les traitements qui l’ont lu. Leurs
résultats sont conservés, mais pas le texte qu’ils ont lu.

### Retrouver des fichiers introuvables

Un document affiche **Fichier introuvable** quand son fichier n’est plus là où il a été ajouté :
le projet vient d’un autre ordinateur sans ses fichiers d’origine, ou les fichiers ont été
déplacés ou renommés. Ses résultats, vos corrections et les exports de tableaux sont tous
conservés, mais ses pages ne peuvent être ni affichées dans la relecture ni relues. La page du
projet indique alors combien de documents n’ont plus leur fichier, avec **Retrouver les
fichiers…** :

1. Cliquez sur **Retrouver les fichiers…**, puis sur **Choisir un dossier…**, et choisissez le
   dossier où se trouvent maintenant les fichiers, ou un dossier au-dessus.
2. Kalamu parcourt ce dossier et ses sous-dossiers, sur votre ordinateur, à la recherche des
   fichiers dont le contenu est exactement celui des fichiers introuvables, quel que soit leur
   nom : un fichier renommé ou déplacé dans un autre dossier est retrouvé. Il compte les fichiers
   au fur et à mesure ; **Arrêter** met fin à la recherche et montre ce qu’elle avait trouvé
   jusque-là. Un très grand dossier, ou des dossiers imbriqués très profondément, ne sont
   parcourus qu’en partie, et Kalamu le dit : choisissez un dossier plus proche des fichiers.
3. Kalamu montre ce qu’il a trouvé (**Trouvé : …**), les fichiers qui portent le nom d’un fichier
   introuvable sans en avoir le contenu (**Même nom, autre contenu : non utilisés**), qu’il
   n’utilise jamais, et ce qui reste introuvable. Rien n’a encore changé.
4. **Utiliser ce fichier** (ou **Utiliser ces 3 fichiers**, pour trois) fait pointer les documents vers les fichiers trouvés, ainsi que les
   traitements qui les ont lus : la relecture affiche de nouveau leurs pages, et **Relancer les
   pages en échec** ou un nouveau traitement les lit. Pour ce qui reste introuvable, choisissez un
   autre dossier.

Kalamu ne fait que lire les fichiers pour comparer leur contenu : il ne les déplace, ne les
copie, ne les renomme ni ne les modifie jamais, et n’envoie rien.

## La chronologie

**Chronologie**, dans le panneau latéral du projet, place les documents selon la date de leur
description : on y voit où le fonds est dense et où il a des lacunes.

- **Barres** compte par année ou par décennie. Pointez une barre, ou passez de l’une à l’autre avec
  les flèches, pour lire son nombre ; cliquez dessus ou appuyez sur Entrée pour lister ses
  documents.
- Une barre plus claire est une date incertaine : *vers 1912*, *1912 ?*, *[1912]*. Un document daté
  sur une période plus longue (*1950-1964*) est un trait sous les barres et n’est compté dans
  aucune.
- **Sans date** et **Date non lue** listent les autres. Kalamu ne devine jamais une date : il lit
  ce que dit la description, en français ou en anglais, en chiffres ou en lettres (*3 mai 1957*,
  *May 1957*, *années 1950*, *XIXe siècle*), et sinon vous laisse décider.
- **Ajouter une collection** et **Ajouter une étiquette** comparent jusqu’à cinq groupes, un
  graphique sous l’autre, sur les mêmes années et à la même échelle. **Part de chaque groupe** rend
  comparables des groupes de tailles différentes.
- **Voir ces documents sur la chronologie**, au-dessus des résultats de **Mots** et sous un mot en
  contexte, ajoute les documents qui contiennent le mot.
- **Exporter les nombres…** les écrit dans un classeur Excel accompagné d’un CSV.

Les dates viennent des [descriptions](describe-sources.md#décrire-vos-sources), qu’un fichier Zotero peut remplir pour
beaucoup de documents à la fois. Rien n’est envoyé.

## Ce qu’il faut vérifier {#ce-quil-faut-verifier}

Dans **À vérifier**, choisissez les motifs qui vous intéressent. **Réinitialiser les filtres**
rétablit les motifs de départ sans changer les documents sélectionnés. En cas d’échec,
**Ouvrir le traitement** vous amène aux commandes de reprise. Ouvrir la liste ou le traitement
ne coûte rien et n’envoie rien. Relancer le traitement peut envoyer les pages au fournisseur
choisi et entraîner des frais.

**À vérifier** rassemble en une seule liste, pour tout le projet, les pages et les réponses qui
ont besoin de vous : celles qui ont échoué ou ont été tronquées, celles que deux modèles ont lues
différemment, les analyses faites sur un texte que vous avez corrigé depuis, et ce qui n’est pas
encore relu. Chaque ligne ouvre sa relecture à la bonne page, sur la lecture du modèle qu’elle
nomme : dans une comparaison, c’est cette lecture qui s’affiche en premier, celle que vous
corrigez et marquez comme relue, les autres étant comparées avec elle. Aucun modèle n’est sollicité pour
construire cette liste. **Retour à la liste** (ou **Retour**) retrouve la liste telle que vous
l’aviez réglée, le clavier sur la ligne ouverte, ou sur la suivante si la relecture a retiré cette
ligne de la liste.

Pour un gros projet qu’on ne peut pas relire en entier, cliquez sur **Tirer au hasard** pour
obtenir un échantillon de pages à relire, de la taille de votre choix. Kalamu affiche le
numéro de tirage : avec ce numéro, un collègue peut tirer les mêmes pages. Vous pouvez aussi
exporter la liste pour garder une trace de ce qui a été vérifié.
