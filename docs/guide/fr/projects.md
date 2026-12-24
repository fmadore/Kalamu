---
layout: guide
lang: fr
title: Projets
order: 5
lede: "Un projet garde ensemble un corpus de sources et tout ce qui en a été tiré, quel que soit le traitement qui l’a produit, et vous offre une recherche, un dictionnaire des noms et la liste de ce qui reste à vérifier."
description: "Organiser ses documents en projets, y chercher, rassembler les noms et relire dans Kalamu."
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
- Un traitement en train d’envoyer les documents du projet quand vous le gardez se met en pause, et
  la préparation de la recherche par le sens s’arrête. Ce qui était déjà parti ne peut pas être
  rappelé : les réponses reçues sont conservées.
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
version plus récente de Kalamu, ou qui contient quoi que ce soit que Kalamu n’enregistre pas dans
un fichier de projet, est refusé, comme à l’ouverture.

### Ouvrir un fichier de projet

Sur l’autre ordinateur (Windows, macOS ou Linux), choisissez **Ouvrir un fichier de projet…** dans la
liste des projets. Il s’ouvre comme un nouveau projet, à côté des autres : rien de ce que
vous avez déjà n’est modifié. Quand le fichier contient les fichiers originaux, Kalamu les
copie dans son dossier de données, dans un dossier propre au nouveau projet. **Supprimer le
projet** (au bas du menu **Projet**) supprime ce dossier avec lui, avec les fichiers de résultats
que des traitements y ont écrits, et le dit avant que vous confirmiez ; les traitements apportés par
le fichier gardent leurs résultats dans Kalamu et indiquent ces originaux comme manquants. Les
fichiers que vous gardez ailleurs ne sont jamais touchés.

Kalamu n’ouvre que ce que peut contenir un projet qu’il a enregistré : un fichier qui contient
autre chose que les types de fichiers que Kalamu sait lire, ou quoi que ce soit que Kalamu
n’enregistre pas dans un fichier de projet, est refusé. Un document dont le fichier, sur cet
ordinateur, n’est pas celui qui a été lu, ou se trouve dans un dossier du réseau
(`\\serveur\dossier`), s’affiche comme **Fichier introuvable** tant que vous n’avez pas indiqué où est
le fichier ([ci-dessous](#retrouver-des-fichiers-introuvables)). Un dossier du réseau depuis lequel
vous avez ouvert le fichier de projet est lu comme d’habitude.

Les traitements du projet continuent d’écrire leurs résultats à côté des originaux. Ceux qui
écrivaient dans un dossier de l’autre ordinateur écrivent dans le dossier propre au projet : sur la
page d’un traitement, **Afficher dans le dossier** l’ouvre.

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

## Décrire vos sources

Chaque document peut être décrit à la fois sur le plan archivistique (**Description
archivistique** : dépôt, fonds, cote, auteur, date, référence, droits) et pour son contexte
d’enquête (**Contexte de terrain et d’entretien** : interlocuteur, rôle ou position sociale,
lieu d’enquête, cadre et conditions, langues parlées, interprète, consentement et accès, numéro
d’entretien). Ce que tous les documents d’un projet ont en
commun se saisit une seule fois, pour le projet (ouvrez **Projet** et choisissez **Modifier**).
Sous **Projet**, **Exporter les descriptions** les écrit dans
trois fichiers portant le nom que vous choisissez : un fichier JSON (`nom.json`), un tableur
pour Excel (`nom.xlsx`) et un CSV (`nom.csv`), dans les colonnes de Kalamu ou dans les vôtres,
que vous pouvez enregistrer pour le projet suivant, à côté du texte corrigé de chaque document,
de son état de relecture ou des réponses de ses analyses.

Seul le nom du fichier JSON vous est demandé. Si vous avez déjà un tableur ou un CSV de ce nom
dans le dossier, Kalamu n’y touche pas : il écrit le tableau sous `nom (2).xlsx` et
`nom (2).csv`, et vous le signale. Les fichiers d’un export précédent de Kalamu, que vous
n’avez pas modifiés depuis, sont remplacés. **Exporter tout le tableau**,
**Exporter la liste** et l’export du dictionnaire protègent vos fichiers de la même façon.

### Remplir les descriptions depuis Zotero

Si vos sources sont des articles, des chapitres ou des livres déjà rangés dans Zotero, Kalamu
peut reprendre leurs références dans un fichier que vous exportez, ce qui vous évite de les
ressaisir. Rien n’est envoyé, et aucun compte Zotero n’est nécessaire : Kalamu lit le fichier
sur votre ordinateur.

1. Dans Zotero, faites un clic droit sur la collection (sur Mac, un Contrôle-clic) et
   choisissez **Exporter la collection…**. Choisissez le format **BibTeX**, cliquez sur **OK**,
   puis enregistrez le fichier. Prenez BibTeX si vous pouvez : il donne le nom du PDF de chaque
   référence, et Kalamu retrouve le document par son nom de fichier. Le format **RIS** est lu
   aussi, tel que l’écrivent Zotero, EndNote et les catalogues de bibliothèque ; Zotero n’y met
   le nom des PDF que si **Exporter les fichiers** est coché (il copie alors chaque PDF à côté du
   fichier). Le format **CSL JSON** est
   lu aussi, mais Zotero n’y met pas le nom des PDF : Kalamu ne peut alors relier une référence
   qu’à un document qui porte le même titre (ou à un PDF que Zotero a renommé
   *Auteur - Année - Titre*).
2. Sur la page du projet, ouvrez **Projet**, choisissez **Remplir les descriptions depuis Zotero**, puis cliquez sur
   **Choisir le fichier…**.
3. Kalamu montre chaque document qu’il a relié à une référence, comment (**Même nom de
   fichier** ou **Même titre**), et ce qu’il remplirait : **Auteur ou producteur** (les
   auteurs), **Date**, **Adresse web** (l’adresse du DOI, ou l’URL), **Référence à citer**, et
   pour les pièces d’archives **Dépôt** et **Cote**. Un document qui porte encore le nom de son
   fichier prend aussi le titre de la référence. Ce que vous avez déjà écrit est gardé, et
   marqué *Gardé, c’est le vôtre*. Décochez ce que vous ne voulez pas.
4. Cliquez sur **Remplir *N* descriptions**. Tant que la fenêtre est ouverte, **Revenir en
   arrière** retire ce qui vient d’être rempli, sauf ce que vous avez modifié depuis. Ensuite,
   une description se modifie comme d’habitude, sur la page de son document.

Sous les correspondances, Kalamu indique ce qu’il a laissé de côté, sans rien deviner : les
documents qui correspondent à plusieurs références (décrivez-les vous-même), les documents
sans référence, les références sans document, et les entrées du fichier qu’il n’a pas pu lire.
Une entrée illisible est écartée sans empêcher la lecture des autres.

**La référence est gardée en entier.** Chaque document rempli garde aussi sa référence entière,
avec sa clé de citation, même si vous aviez déjà écrit toutes les parties de sa description. La
page du document le dit sous **Référence** (*Référence gardée de votre bibliothèque, clé de
citation …*), et **Oublier cette référence** la retire si ce n’était pas la bonne, sans toucher à
la description. La clé relie une analyse à votre bibliothèque : une colonne `citation_key`
s’ajoute au tableau des réponses et à celui des descriptions du projet, un profil d’export peut
la placer (**Clé de citation**), et le `provenance.json` de chaque résultat la donne. Le JSON des
descriptions contient la référence elle-même, en CSL JSON.

## Chercher dans un projet

Choisissez **Mots**, saisissez votre requête et sélectionnez une collection ou tout le projet.
Ouvrez **Filtres** pour choisir le mode de recherche, les étiquettes, les tâches, l’état de
relecture ou les résultats à parcourir. Les filtres actifs restent visibles une fois le panneau
fermé. **Réinitialiser les filtres** conserve les mots et la collection. Après avoir ouvert un
passage, utilisez **Retour** pour retrouver la même occurrence.
Pour reconstruire l’index local, dépliez **Comment Kalamu prépare le texte pour la recherche**.

La **Recherche** trouve tous les passages des documents du projet qui contiennent vos mots, dans
le texte tel que vous l’avez corrigé. Elle ne tient pas compte des majuscules, des accents ni
des voyelles brèves de l’arabe. Vous pouvez demander tous les mots n’importe où sur une page, ou
à quelques mots les uns des autres, et limiter la recherche à une collection, une étiquette, une
tâche ou un état de relecture. Chaque résultat ouvre sa source à l’endroit voulu. Quand la case
**Chercher aussi ce que les modèles en ont écrit : analyses et tables des matières** est
cochée, les résultats trouvés dans ces réponses sont marqués **Écrit par un modèle**, et tout nom
que vous avez ajouté vous-même à une liste d’analyse porte la mention **Écrit par vous**.

La recherche se fait sur votre ordinateur ; rien n’est envoyé. À chaque recherche, Kalamu
indique ce qui a été parcouru et ce qui ne l’a pas été (documents pas encore lus, pages en
échec), pour qu’on ne prenne pas une recherche sans résultat pour la preuve d’une absence.

### Un mot en contexte

Dans **Recherche**, choisissez **Mots en contexte** pour relever chaque endroit où figure un mot,
une ligne par occurrence avec les mots qui le précèdent et le suivent : c’est une concordance.
Elle répond aux questions d’usage (qui est appelé *imam*, et quand apparaît *laïcité* ?), alors que
**Mots** sert à retrouver un passage.

1. Saisissez le mot sous **Mots en contexte** et cliquez sur **Relever**. `*` remplace n’importe
   quelles lettres (`imam*` trouve *imams* et *imamat*), plusieurs mots sont cherchés côte à côte,
   et `OU` en capitales entre deux mots trouve l’un ou l’autre.
2. Ouvrez **Options** pour **Ignorer les accents**, **Distinguer les capitales**, chercher des
   **Mots proches les uns des autres** ou afficher plus de mots de chaque côté. **Graphies des
   imprimés anciens** confond *u* et *v*, *i* et *j*, *ſ* et *s*, et réunit les mots coupés en fin
   de ligne.
3. Cliquez sur une ligne pour ouvrir la relecture à cet endroit. **Retour** ramène à la ligne.

Ici les accents comptent, contrairement à **Mots**, parce que *ou* et *où* ne sont pas le même mot,
et seuls les mots entiers sont relevés.

- **Dans le temps** montre la fréquence du mot pour 10 000 mots, par année ou par décennie, selon
  la date de la description de chaque document. Un document sans date, ou dont la date couvre
  plusieurs barres, n’est pas dessiné, et l’écran dit combien d’occurrences cela laisse de côté.
- **Par document** donne pour chaque document le nombre d’occurrences, le nombre de mots et la
  fréquence.
- **Mots souvent à côté** liste les mots qui se trouvent à cinq mots au plus de lui plus souvent
  qu’ailleurs sur les mêmes pages.
- **Exporter les lignes…** écrit toutes les lignes, et **Exporter les fréquences…** le tableau par
  document, chacun dans un classeur Excel accompagné d’un CSV. Leurs en-têtes sont en anglais.

Chaque document est lu une seule fois, pour qu’une page lue par deux modèles ne compte pas double :
dans sa lecture préférée, ou dans la seule qu’il ait. Un document qui a plusieurs lectures et
aucune préférée est laissé de côté et nommé sous le total : choisissez-en une pour l’inclure. Pour
compter plutôt dans des traductions ou des résumés, changez **Texte lu** dans les **Options**.
L’écran montre au plus 1 000 lignes, prises dans chaque document à tour de rôle ; tout est compté,
et l’export contient toutes les lignes.

Un compte vaut ce que vaut le texte : un mot mal lu par un modèle n’est pas trouvé. Vérifiez
quelques lignes sur leurs pages avant de citer un chiffre.

### Vérifier vos citations

Avant d’envoyer un chapitre, **Citations**, dans **Recherche**, compare ce qu’il cite aux documents
du projet. Aucun modèle n’est interrogé, rien n’est envoyé, et votre brouillon est seulement lu.

- **Une citation** : collez-la et cliquez sur **La vérifier**. Écrivez `[...]` là où elle est
  coupée.
- **Tout un brouillon** : cliquez sur **Vérifier un brouillon Word…** et choisissez le fichier
  `.docx`. Kalamu vérifie chaque passage entre guillemets d’au moins cinq mots et chaque paragraphe
  détaché comme une citation, dans le texte, les notes de bas de page et les notes de fin.

Chaque citation reçoit l’un de quatre verdicts :

| Verdict | Ce qu’il veut dire |
| --- | --- |
| **Exacte** | Tous les mots, dans l’ordre. Les capitales, la ponctuation et les espaces ne sont pas comparées. |
| **Proche** | Quelques mots diffèrent. |
| **Diffère** | C’est bien ce passage, changé à plusieurs endroits. |
| **Introuvable** | Dans aucun des textes lus. Elle vient peut-être d’un ouvrage hors du projet, ou d’une page non lue ou mal lue. |

Pour **Proche** et **Diffère**, votre brouillon et la source sont affichés l’un au-dessus de
l’autre, les mots qui diffèrent soulignés ; ▵ marque des mots omis. Quand la note ou la parenthèse
qui suit la citation donne une page, Kalamu la compare à celle où il l’a trouvée. Si toutes les
pages d’un document sont décalées par rapport à son fichier, comme après une couverture et une
préface, il le dit au lieu de signaler chacune.

**Ouvrir en relecture** montre le passage à côté de sa page : un mot qui diffère peut être votre
erreur ou celle du modèle. **Exporter la liste et un rapport…** écrit un classeur, un CSV et un
rapport Word pour travailler, avec des en-têtes en anglais.

Une citation que vous avez traduite vous-même n’est pas trouvée dans le texte original. Pour la
vérifier dans une traduction faite avec Kalamu, choisissez cette tâche sous **Texte lu**.

## La recherche par le sens, et la carte {#la-recherche-par-le-sens-et-la-carte}

La recherche par mots trouve ce qui est écrit. La recherche par **Sens** trouve les passages qui
parlent de ce que vous décrivez, mais avec d’autres mots que les vôtres : une question comme
*les conflits fonciers* peut faire ressortir un passage qui dit *la querelle à propos du terrain
à côté du marché*.

Elle s’appuie sur des nombres qu’un modèle calcule à partir de votre texte. Il faut donc la
préparer une première fois :

1. Dans la **Recherche** du projet, choisissez **Sens**, puis un modèle. EmbeddingGemma 2
   fonctionne sur votre ordinateur, après un téléchargement dans
   **Paramètres › Modèles hors ligne** : rien n’est envoyé et rien n’est facturé. Gemini, OpenAI
   et Mistral sont plus rapides et coûtent un peu. Pour eux, Kalamu vous demande d’abord votre
   accord, en précisant que le texte corrigé des documents du projet sera envoyé à ce
   fournisseur, puis chaque question que vous taperez. Un modèle de plongements d’un serveur
   Ollama à vous est aussi proposé ici, une fois son essai réussi dans
   **Paramètres › Ollama et autres serveurs** : sur cet ordinateur, rien n’en sort et rien n’est
   facturé ; sur le réseau, Kalamu demande d’abord votre accord, en nommant le serveur et son hôte
   ([Ollama et autres serveurs](other-servers.md#pour-la-recherche-par-le-sens)).
2. Avant tout envoi, Kalamu montre une estimation du coût de la préparation. Lancez-la ; vous
   pouvez la mettre en pause, et elle reprend là où elle s’était arrêtée.
3. Tapez une question ou une description. Les documents sont classés selon leur meilleur
   passage, quelle que soit leur longueur, et chaque passage ouvre sa source à l’endroit voulu.

Quand vous corrigez du texte, Kalamu indique combien de pages ont changé et propose de les mettre
à jour. Il ne le fait jamais de lui-même avec un modèle payant.

**Images, audio et vidéo (hors ligne).** Quand un projet utilise EmbeddingGemma 2 et que vous avez
téléchargé **EmbeddingGemma 2 — images, audio et vidéo** (555 Mo) dans **Paramètres › Modèles hors
ligne**, les réglages proposent aussi **Préparer images, audio et vidéo** pour indexer localement
les photographies, pages de PDF, tranches audio de 4 minutes et vidéos (leur piste audio avec le
FFmpeg audio embarqué de Kalamu, ou des images extraites lorsqu’un FFmpeg complet est disponible)
dans le même espace à 768 dimensions (rien ne quitte l’ordinateur, les fichiers d’origine ne sont
jamais modifiés, et la préparation peut être mise en pause puis reprise). Cochez **Inclure les
images, l’audio et la vidéo** dans les filtres de recherche pour les classer avec le texte ; chaque
résultat porte son étiquette **Image** (avec la page), **Audio** ou **Vidéo** (avec le créneau
horaire). La recherche texte par défaut et la **Carte** des documents ne changent pas.

![Une recherche par le sens : une question en mots simples, et les documents les plus proches avec leurs passages](../../store/screenshots/windows/fr/05-search.png)
*Une question dans vos mots trouve les passages qui le disent dans les leurs, chacun avec sa proximité.*

La **Carte** montre chaque document du projet sous la forme d’un point, près des documents qui
lui ressemblent, regroupés par collection ou par étiquette. Choisissez un point pour voir ses
plus proches voisins dans la liste à côté. Voyez-la comme une porte d’entrée, pas comme un
résultat : les positions sont approximatives, les axes ne veulent rien dire, et le point d’un
long document est une moyenne de tout ce qu’il contient. Les documents presque superposés sont
dessinés un peu écartés, en petit cercle ; zoomez pour les voir à leur place.

![La carte d’un projet regroupée par collection, un document choisi avec ses plus proches voisins](../images/fr/map.png)
*La carte : un document choisi, et les documents les plus proches de lui.*

### Une réponse à partir des passages trouvés

Sous les résultats d’une recherche par le sens, **Écrire une réponse à partir de ces passages**
demande à un modèle quelques phrases qui rassemblent ce que disent les passages. Rien n’est
envoyé avant que vous appuyiez dessus, puis sur **Écrire la réponse** ; une recherche par le sens
sans demande de réponse n’envoie rien de plus qu’avant.

- **Ce qui est envoyé, et à qui.** Votre question et les passages les plus proches (douze au
  plus, jusqu’à 16 000 caractères en tout), numérotés, au modèle que vous choisissez parmi ceux qui
  analysent un texte. Aucun titre de document, nom de fichier ou nom de projet n’est envoyé. Le
  panneau nomme le fournisseur et dit combien de passages, de combien de documents, et combien
  de caractères partent. Ce fournisseur n’est pas forcément celui qui a préparé la recherche par
  le sens : la première fois que vous lui envoyez quelque chose, Kalamu vous demande votre accord,
  comme pour un traitement. Un modèle sur cet ordinateur n’envoie rien.
- **Ce que cela coûte.** Le panneau montre l’estimation avant l’envoi (*Environ…*) ; un modèle
  sur cet ordinateur ne coûte rien. Le coût de la réponse est affiché avec elle et enregistré
  dans **Paramètres › Dépenses**, avec le projet. Quand les dépenses du mois atteignent le
  plafond fixé là, rien n’est envoyé. La même question sur les mêmes passages avec le même modèle
  est montrée de nouveau sans frais (*Déjà demandé : la réponse gardée est montrée de nouveau,
  sans frais.*).
- **Comment la lire.** Chaque phrase est suivie de ses citations, chacune ouvrant la relecture
  sur ses mots ; les **Passages envoyés** sont listés dessous, chacun ouvrant la relecture là où
  il commence. Kalamu vérifie que chaque citation se trouve mot pour mot dans son passage. Une
  phrase dont aucune citation n’a été retrouvée n’est jamais montrée comme faisant partie de la
  réponse : elle est mise à part, sous **Phrases qui n’ont pas pu être vérifiées**, et il ne faut
  pas s’y fier.
- **Quand les passages ne répondent pas**, le panneau le dit au nom du modèle : *Selon (modèle),
  les passages trouvés ne répondent pas à cette question.* C’est le jugement du modèle, non celui
  de Kalamu. Cela ne veut pas dire que les documents n’en parlent jamais : essayez d’autres mots,
  une recherche par mots, ou **Lesquels parlent de ma question ?** pour faire lire chaque
  document.
- **Quand aucune citation n’a pu être vérifiée**, le modèle a écrit une réponse, mais aucune de
  ses citations ne se trouve mot pour mot dans les passages, et le panneau dit : *(modèle) a écrit
  une réponse, mais aucune de ses citations ne se trouve mot pour mot dans les passages : rien
  n’en est donc montré.* Ses phrases sont listées sous **Phrases qui n’ont pas pu être
  vérifiées**. Un autre modèle, ou la question posée autrement, peut donner une réponse
  vérifiable.
- **Copier la réponse** copie ses phrases avec les numéros de leurs passages, et les passages
  avec leur document, leur page ou leur moment et les mots cités.

> La réponse est écrite seulement à partir des passages listés, pas de tous les documents, ni de
> ce que le modèle sait par ailleurs. Elle n’est pas encore gardée avec le projet : copiez-la si
> vous en avez besoin. Ce n’est pas une conversation : une nouvelle question est une nouvelle
> recherche.

La recherche par les mots, la recherche par le sens et ses réponses se lancent aussi depuis un
terminal, avec le même index et les mêmes règles de consentement : voyez [Chercher dans un
projet](command-line-projects.md#chercher) en ligne de commande.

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

Les dates viennent des [descriptions](#décrire-vos-sources), qu’un fichier Zotero peut remplir pour
beaucoup de documents à la fois. Rien n’est envoyé.

## Le dictionnaire

Les personnes, lieux, organisations et termes relevés par vos analyses sont rassemblés dans le
**Dictionnaire** du projet. Une même personne s’écrit souvent de plusieurs façons (une autre
translittération, des initiales, le nom de famille en premier) : le dictionnaire vous permet de
réunir ces graphies en une seule entrée, sous le libellé de votre choix.

![Le dictionnaire des noms d’un projet, avec des regroupements proposés](../images/fr/dictionary.png)
*Le dictionnaire : des graphies réunies en entrées, avec les regroupements proposés par un modèle.*

- Vous pouvez regrouper des entrées vous-même, ou cliquer sur
  **Demander à un modèle de proposer des regroupements**. Une proposition n’est jamais qu’une
  proposition : vous l’acceptez, la modifiez ou la refusez, et deux noms que vous avez décidé de
  garder séparés ne sont plus proposés.
- Les exports peuvent donner les réponses des analyses telles que le modèle les a écrites, ou
  sous les libellés de votre dictionnaire.
- Vous pouvez donner à une nouvelle analyse les noms déjà présents dans le dictionnaire, pour
  qu’elle les écrive comme vous.

### Traductions pour un glossaire

Une ligne peut porter la traduction que vous voulez pour elle, une par langue. Ouvrez ses détails,
choisissez la **Langue** sous **Traductions**, tapez la **Traduction** et cliquez sur
**Enregistrer**. Quand vous traduisez ensuite des documents du projet, le
[Glossaire](tasks.md#traduire-un-texte) de Nouveau traitement les reprend toutes d’un coup,
chacune avec toutes les graphies de son entrée. Elles sont gardées avec le dictionnaire : elles
figurent donc dans son export et dans un
[fichier de projet](#enregistrer-un-projet-dans-un-fichier). Les écrire n’envoie rien.

### Pseudonymes

Un comité d’éthique, un entrepôt de données ou un éditeur peut demander des transcriptions
d’entretiens où les noms sont remplacés. Le dictionnaire peut faire ce rechercher-remplacer pour
vous, nom par nom, en vous montrant chaque endroit où il l’a fait.

1. Dans le dictionnaire, cliquez sur **Pseudonymes**. Une colonne **Remplacé par** apparaît.
   Cliquez de nouveau sur **Pseudonymes** pour la masquer ; rien de ce que vous avez saisi n’est
   perdu.
2. Cliquez sur un nom pour en afficher le détail, saisissez son **Remplacement** (*Personne 1*,
   *Lieu 2*) et cliquez sur **Enregistrer**. **Proposer** remplit le type de nom et le prochain
   numéro libre ; rien n’est envoyé. Toutes les graphies réunies dans l’entrée sont remplacées,
   ainsi que son libellé. **Retirer le remplacement** l’enlève.
3. Sur la page d’un document du projet, la carte **Copie pseudonymisée** apparaît dès que le
   dictionnaire compte un remplacement. Cliquez sur **Afficher la copie pseudonymisée** : la copie
   est faite à partir du texte retenu par le projet pour ce document (la lecture que vous avez
   retenue, avec vos corrections et les noms des personnes qui parlent), et chaque nom remplacé est
   marqué à sa place et listé sous *Ce qui a été remplacé*. Cliquez sur un nom marqué pour le
   laisser tel quel à cet endroit (une personne appelée Rose, et une rose du jardin) ; cliquez de
   nouveau pour le remplacer. Dans une langue écrite sans espaces, comme le chinois, le japonais ou
   le thaï, un nom court peut aussi se trouver à l’intérieur d’un mot plus long : regardez ce qui a
   été remplacé. Kalamu garde ces choix pour le texte du document : la copie les
   montre de nouveau la prochaine fois que vous l’ouvrez.
4. Un nom de famille ou un prénom peut encore se trouver seul dans la copie. La carte liste ces mots
   sous *Parties d’un nom remplacé encore dans la copie*, avec le nombre de fois où chacun apparaît,
   et les souligne dans le texte. Kalamu ne les remplace pas de lui-même, car quelqu’un d’autre peut
   porter le même nom. **Remplacer par Personne 1** remplace aussi un mot : il devient une graphie
   de ce nom dans le dictionnaire, pour tous les documents du projet, et vous pouvez toujours le
   laisser tel quel là où il désigne quelqu’un d’autre.
5. Cliquez sur **Exporter la copie pseudonymisée…** pour l’enregistrer en fichier texte. Le fichier
   ne contient que le texte de la copie.

Le document, son texte et vos corrections ne sont jamais modifiés : la copie est refaite chaque
fois que vous l’ouvrez, à partir du texte et du dictionnaire tels qu’ils sont.

Le fichier exporté est toujours la copie que vous avez lue. Si le dictionnaire a changé après
l’affichage de la copie (un nom qui a reçu un remplacement, deux entrées fusionnées, une graphie
retirée, un remplacement modifié ou retiré, un nom laissé tel quel depuis une autre fenêtre),
l’export est refusé : la copie est affichée de nouveau, telle que le fichier la contiendrait, pour
que vous la relisiez avant de l’exporter. Un nom laissé tel quel ne vaut que pour le texte sur
lequel vous l’avez choisi : une fois le texte corrigé, ou si le dictionnaire lit ce nom autrement,
il est de nouveau remplacé et la carte le signale (*Un nom que vous aviez laissé tel quel est de
nouveau remplacé…*) ; relisez alors la copie.

> **Une copie pseudonymisée n’est pas anonyme.** Kalamu remplace seulement les noms auxquels vous
> avez donné un remplacement, et seulement là où le texte les écrit comme le dictionnaire
> (majuscules, accents, apostrophes et retours à la ligne mis à part, et aussi quand un trait d’union
> coupe un nom en fin de ligne ou que le numéro d’une note le touche). Il ne trouve ni un nom écrit
> autrement, ni un nom absent du dictionnaire, ni les détails qui désignent quelqu’un sans le
> nommer : un métier, un village, un parent, une date. Relisez la copie en entier avant de la
> partager. Un enregistrement garde les voix : partagé avec sa transcription, il permet de
> reconnaître qui parle.

Les remplacements, et les noms que vous avez laissés tels quels, sont gardés sur cet ordinateur,
dans la base de données de Kalamu. Ils ne figurent ni dans l’export du dictionnaire, ni dans un
projet enregistré dans un fichier ; supprimer le projet ou le document les supprime.
**Enregistrer la table des remplacements…**, affiché avec les pseudonymes, les écrit à la demande
(un classeur Excel, et un CSV à côté) : ce fichier relie chaque pseudonyme au vrai nom, gardez-le donc à
part des copies que vous partagez.

Depuis la **Copie pseudonymisée** d’un document, vous pouvez aussi lancer **Analyser cette
copie pseudonymisée…** ou **Vérifier les identifiants indirects…** (afin de repérer métiers,
fonctions, liens familiaux ou dates qui pourraient encore identifier quelqu’un). Kalamu fige la
copie affichée et n’envoie qu’elle au modèle choisi, sous le titre du document où les noms sont
remplacés : jamais le nom ni l’emplacement du fichier d’origine, ni un nom remplacé. Les résultats
portent ce même nom, à côté de l’original, et leur `provenance.json` ne nomme ni l’original ni son
projet. Un projet gardé sur cet ordinateur le reste : sa copie et ses analyses sur
copie pseudonymisée ne peuvent alors tourner que sur un modèle hors ligne ou un serveur local de
cet ordinateur.

## Thèmes entre entretiens et mémos analytiques

![Matrice Thèmes d’un projet comparant les thèmes rapprochés entre entretiens, avec les badges Guide et Émergé, les thèmes absents et l’export REFI-QDA](../images/fr/themes.png)
*Thèmes entre entretiens : comparez les thèmes du guide et émergés cas par cas, consultez les citations ou exportez un projet REFI-QDA (`.qdpx`).*

La section **Thèmes** d’un projet réunit les analyses d’entretiens dans une matrice cas × thèmes
rapprochée par le dictionnaire du projet, tout en listant à part les thèmes du guide absents.
Cliquez sur une case ou un thème pour consulter chaque citation (avec locuteurs et plage de prises
de parole), ouvrir sa relecture, exporter la matrice ou les citations (Excel/CSV) ou exporter tout
le projet au format `.qdpx` (**Exporter le projet (.qdpx)…**).

- **Synthétiser entre entretiens…** demande au modèle choisi (local ou en ligne, après estimation
  et consentement) une synthèse transversale des citations d’un thème, dont chaque phrase est
  vérifiée mot pour mot contre les passages envoyés ; cochez **Comparer les tensions et
  contre-exemples (contre-lecture)** pour faire ressortir divergences et cas contraires.
- **Préparer le prochain entretien…** récapitule la couverture du guide dans les entretiens déjà
  analysés et propose des relances sur les pistes peu explorées.
- Les **Mémos analytiques et notes de terrain** s’affichent sur la fiche de chaque document et sur
  chaque thème ou citation dans **Thèmes**. Ils restent enregistrés localement dans la base et les
  fichiers projet, peuvent être exportés en Markdown (**Exporter les mémos (.md)…**) et passent
  comme notes dans l’export `.qdpx` complet du projet sans être envoyés à un modèle.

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
