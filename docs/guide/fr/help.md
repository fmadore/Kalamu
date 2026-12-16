---
layout: guide
lang: fr
title: En cas de problème
nav: Dépannage
order: 10
lede: "Les problèmes les plus courants, et que faire pour chacun."
description: "Résoudre les problèmes dans Kalamu, avec les réponses aux questions fréquentes."
---

[English](../help.md)

## Une clé ne fonctionne pas

Dans **Paramètres › Clés d’API**, cliquez sur **Tester**. Si le fournisseur refuse la clé,
vérifiez que vous l’avez copiée en entier, qu’elle n’a pas été supprimée sur le site du
fournisseur, et que la facturation est bien configurée sur le compte (la plupart des
fournisseurs refusent les appels à l’API sans elle, même pour les modèles bon marché).

Si Kalamu indique qu’un proxy ou un pare-feu a répondu à la place du fournisseur, la clé n’a
pas été vérifiée : le réseau sur lequel vous êtes arrête la requête avant qu’elle n’atteigne le
fournisseur. Kalamu passe par le proxy que votre système utilise ; demandez aux administrateurs
du réseau de laisser Kalamu joindre le fournisseur, ou connectez-vous par un autre réseau. Un
proxy qui demande un nom et un mot de passe ne peut pas encore être utilisé.

## Un traitement s’est arrêté, ou des pages ont échoué

Ouvrez le traitement : chaque page en échec explique la raison en langage clair. Les causes
habituelles sont une connexion perdue, un fournisseur surchargé (Kalamu attend et réessaie tout
seul), ou une page que le fournisseur refuse. Cliquez sur **Relancer les pages en échec** sur la
page du traitement : seul ce qui a échoué est renvoyé.

Une analyse qui renvoie une réponse vide pour un long texte n’est pas conservée : Kalamu
réessaie avec davantage de réflexion à chaque fois quand le modèle le permet (*Moyenne*, puis
*Élevée*), et garde la première réponse complète en indiquant le niveau utilisé. Si toutes les
tentatives restent vides, la page liste les niveaux essayés : choisissez un autre modèle plutôt
que de relancer.

Un traitement mis en pause, ou interrompu parce que l’application a été fermée, se trouve en bas
de la barre latérale, sous *À reprendre*.

## Un fournisseur demande à Kalamu de ralentir

Les fournisseurs limitent le nombre de requêtes qu’un compte peut envoyer par minute, et leurs
offres d’entrée de gamme en permettent peu. Quand un fournisseur refuse pour cette raison,
Kalamu attend aussi longtemps qu’il le demande, et tous les traitements qui envoient à ce
fournisseur attendent avec lui ; puis Kalamu envoie plus lentement, et accélère de nouveau à
mesure que les réponses reviennent. Un tel refus ne compte pas parmi les essais d’une page :
une série de refus ne fait plus échouer des pages qu’une minute d’attente aurait lues.

Si vous connaissez la limite de votre compte, indiquez-la dans **Paramètres › Clés d’API** :
sous le fournisseur, ouvrez **Plus de choix** et remplissez **Requêtes par minute, au plus**. Elle
s’applique tout de suite, aux traitements en cours aussi, et la laisser vide la retire. Cela ne
coûte rien et n’envoie rien.

## La connexion a été perdue pendant un traitement

Quand trois requêtes de suite vers un fournisseur ne peuvent pas se connecter (le réseau est
tombé, l’ordinateur s’est mis en veille), Kalamu met le traitement en pause et l’indique :
*Mis en pause par Kalamu*. Rien n’est perdu : les pages en cours de lecture retournent dans la
file, et rien n’est payé deux fois. Le traitement reprend de lui-même dès que le fournisseur
répond de nouveau ; pour le savoir, Kalamu lui demande la liste de ses modèles, au bout de
15 secondes puis moins souvent, ce qui est gratuit et n’envoie aucun de vos fichiers. Cliquez
sur **Reprendre** pour essayer tout de suite, ou sur **Mettre en pause** pour le laisser en pause jusqu’à
ce que vous le repreniez.

Pendant qu’un traitement tourne, Kalamu empêche l’ordinateur de se mettre en veille (l’écran
peut tout de même s’éteindre). Un traitement qui attend un lot en mode moins cher ne le garde pas
éveillé : le fournisseur fait le travail, et Kalamu recueille les réponses quand l’ordinateur sort
de veille.

## Le texte est coupé, ou des lignes manquent

- Une page signalée comme tronquée a atteint la longueur maximale que le modèle peut écrire :
  envoyez moins de pages à la fois.
- Des lignes qui manquent au milieu d’une page sont une erreur du modèle. Faites lire la page
  par un second modèle et [comparez](review.md#comparer-des-modeles), ou prenez un modèle plus
  puissant pour ces pages.
- Pour une double page photographiée en une seule image, acceptez la correction que propose
  Nouveau traitement, afin que chaque page soit lue séparément.

## Un serveur à vous ne répond pas

Quand l’ajout d’Ollama ou du serveur d’une université échoue, ou qu’un de ses modèles ne marche
plus, Kalamu dit pourquoi en une phrase ; [Ollama et autres
serveurs](other-servers.md#quand-cela-ne-marche-pas) liste chacune avec ce qu’il faut vérifier.

## Un modèle hors ligne est très lent

C’est normal sur un ordinateur sans processeur graphique utilisable, surtout pour les modèles de
vision et de langue. Prenez une taille de Whisper plus petite, Tesseract pour l’imprimé net, ou
un modèle en ligne. Voir [Travailler hors ligne](offline.md#a-quelle-vitesse).

## Un modèle hors ligne a manqué de mémoire

Si une page échoue avec « L’ordinateur a manqué de mémoire, ou de mémoire graphique, pour le
modèle hors ligne », c’est qu’elle en demandait plus qu’il n’en restait de libre à ce moment, ce
qui peut arriver sur un Mac de 8 Go avec d’autres applications ouvertes. Kalamu l’a déjà relue
une fois de lui-même, quelques secondes plus tard, et la mémoire a encore manqué. Fermez d’autres
applications, puis cliquez sur **Relancer les pages en échec** : les pages déjà lues sont
gardées. Si cela se reproduit, choisissez un modèle plus petit. Les mots du moteur lui-même sont
dans le journal, et dans le fichier de diagnostic que vous enregistrez pour un signalement.

## Le coût est plus élevé que prévu

Regardez ce que le traitement a réellement consommé, et le prix du modèle dans la liste.
L’estimation compte ce que le modèle écrit et la réflexion qui lui est facturée avant d’écrire,
au niveau choisi sous *Réflexion* (certains modèles, comme Gemini 4, réfléchissent bien plus
que d’autres), et compte comme des pages pleines de petits caractères celles lues avec le prompt
*Journal ou magazine* et celles d’un PDF dont la couche de texte est en petits caractères. Une
zone relue est comptée pour la partie de la page envoyée. Les longues pages manuscrites, un
journal numérisé en images et lu avec un autre prompt, et les analyses aux longues réponses
peuvent encore coûter plus que les moyennes de l’estimation. Pour le lot suivant : un modèle plus
petit, ou le [mode moins cher](costs.md#trois-facons-de-payer-moins).

## Où sont mes résultats ?

Sur votre ordinateur, dans le dossier de données de Kalamu, jusqu’à ce que vous supprimiez le
traitement. Supprimer un traitement supprime ses corrections et sa place dans vos projets ; les
réponses des modèles restent dans le cache de Kalamu, pour que les mêmes pages ne soient jamais
payées deux fois, jusqu’à ce que **Supprimer les résultats inutilisés** (**Paramètres › Stockage**)
les retire. Vos fichiers d’origine ne sont jamais touchés. Pour garder ou partager des résultats,
exportez-les.

Ce qui est supprimé est effacé des fichiers de Kalamu au fur et à mesure, et non laissé dans
leur espace libre. Il reste dans les [copies de sécurité](#les-copies-de-securite-de-votre-travail)
jusqu’à ce qu’elles soient remplacées, après trois jours où vous ouvrez Kalamu.

## Ce que Kalamu garde, et la place que cela prend

**Paramètres › Stockage** montre le dossier de données de Kalamu, avec **Afficher
dans l’Explorateur de fichiers** (**Afficher dans le Finder** sur un Mac, **Afficher dans le
gestionnaire de fichiers** sous Linux), et ce que prend
chaque partie : modèles hors ligne, fichiers originaux des fichiers de projet, traitements,
réponses et corrections, textes figés, index de la recherche et vecteurs, copies de sécurité,
journaux et copies de travail. Sous chacune, une ligne indique ce qu’il en coûte de la vider et
où cela se fait : supprimer un modèle hors ligne est réversible gratuitement (il suffit de le
télécharger de nouveau), alors que les vecteurs de la recherche par le sens ne se refont qu’en
payant de nouveau leur calcul. **Vider les copies pour l’écoute** libère les copies
d’enregistrements converties pour le lecteur de la relecture ; elles sont refaites, sur votre
ordinateur, à la lecture. La mesure n’envoie rien.

## Déplacer les données de Kalamu sur un autre disque

Quand le disque du système est petit, ou que vous voulez vos données sur un disque chiffré,
utilisez **Déplacer…** dans **Paramètres › Stockage**. Choisissez un dossier : Kalamu
dit combien il va copier et la place libre sur ce disque, puis copie tout et relit chaque
fichier pour le vérifier. Vous pouvez continuer à travailler pendant ce temps, ou appuyer sur
**Arrêter**. Une fois la copie vérifiée, **Redémarrer maintenant** (ou la prochaine ouverture de
Kalamu) passe au nouveau dossier : Kalamu y reporte ce qui a changé depuis la copie, copie la
base de données entière et la vérifie, et seulement alors utilise le nouveau dossier. Si quoi
que ce soit échoue en route, Kalamu continue avec l’ancien dossier et le dit. **Annuler le
déplacement** abandonne une copie en attente de redémarrage et la supprime.

L’ancien dossier reste tel quel, avec un court `MOVED.txt`, jusqu’à ce que vous le supprimiez.
Vos journaux et les copies pour l’écoute ne sont pas copiés. Le déplacement attend qu’aucun
traitement ne soit en cours.

Pour revenir au dossier d’où les données ont été déplacées, renommez d’abord cet ancien dossier
ou déplacez-le ailleurs, en le gardant tant que vous n’êtes pas sûr de ne plus en avoir besoin,
puis utilisez **Déplacer…** et choisissez le dossier qui le contenait : Kalamu y copie le dossier
des données en usage, comme pour tout déplacement. Kalamu refuse de copier par-dessus l’ancien
dossier tant qu’il est là, car ce qui y a été fait pendant que le dossier déplacé était
introuvable n’est que là.

Kalamu refuse un dossier que OneDrive, Dropbox, Google Drive, iCloud Drive ou un autre service
synchronise, pour autant qu’il puisse le savoir : un service qui copie la base de données
pendant que Kalamu y écrit peut l’endommager. Sur un Mac, il prévient pour les dossiers Bureau et
Documents, qu’iCloud synchronise peut-être. Si le dossier déplacé est sur un disque qui n’est
pas branché à l’ouverture de Kalamu, Kalamu demande s’il faut **Utiliser le dossier de cet
ordinateur** pour cette fois ou **Quitter**, pour brancher d’abord le disque. Quitter Kalamu
pendant que cette fenêtre est affichée, ou la fermer, ferme l’application. Le Kalamu du Mac
App Store ne peut pas déplacer son dossier de données, que macOS garde pour lui ; la copie
installée depuis l’image disque le peut.

## Le disque est plein

Avant qu’un traitement démarre, Kalamu vérifie que le disque de ses données a au moins 1 Go
libre, et le disque où les résultats sont écrits au moins 256 Mo. Sinon, ou si le disque se
remplit pendant le traitement, Kalamu met le traitement en pause et le dit : *Mis en pause par
Kalamu*, avec le disque plein. Les pages déjà lues sont gardées. Libérez de la place
(**Paramètres › Stockage** montre ce que Kalamu garde), puis appuyez sur **Reprendre**.
Une page dont la réponse est arrivée au moment où le disque s’est rempli est redemandée, et de
nouveau payée. L’espace disponible est aussi vérifié pour un fichier de projet : le disque de
destination doit disposer de la taille du fichier plus 256 Mo, et l’ouverture d’un fichier de
projet demande sa taille sur le disque des données de Kalamu, avec 1 Go libre en plus. Sinon,
Kalamu n’écrit rien et dit combien de place est libre et combien il en faudrait. Ailleurs (un
export, un tableau), un disque plein donne le même message qu’un traitement : libérez de la
place et réessayez.

## Les copies de sécurité de votre travail {#les-copies-de-securite-de-votre-travail}

Kalamu garde tout (vos traitements, vos corrections, vos projets et les réponses que vous avez
payées) dans un seul fichier, sa base de données. Il copie ce fichier de lui-même : une fois
chaque jour où vous ouvrez Kalamu, les trois dernières copies étant gardées, et une fois avant
qu’une mise à jour ne le modifie. Les copies restent sur votre ordinateur. **Paramètres ›
Stockage › Copies de sécurité** les liste avec leur date et leur taille, montre leur dossier
avec **Afficher dans l’Explorateur de fichiers** (**Afficher dans le Finder** sur un Mac, **Afficher
dans le gestionnaire de fichiers** sous Linux), et
**Ouvrir cette copie…** en ouvre une à la place de la base, après vous l’avoir demandé : Kalamu
redémarre, et la base telle qu’elle était est gardée dans le même dossier, *Mise de côté* ;
rien n’est donc effacé. Le travail fait après la date de la copie n’apparaît pas. Ouvrir une
copie attend qu’aucun traitement ne soit en cours.

Une copie n’est pas faite s’il devait rester moins de 1 Go libre sur le disque ; les Paramètres
le disent alors. Libérez de la place, et la copie du lendemain sera faite.

### Une copie à un second endroit

Ces copies sont sur votre ordinateur : s’il est perdu, volé ou en panne, elles disparaissent
avec lui. Sous la liste, **Garder aussi une copie dans un autre dossier…** vous demande un
dossier : celui que OneDrive, Google Drive, iCloud Drive, Dropbox ou Proton Drive synchronise,
ou une clé USB. Avant d’y écrire quoi que ce soit, Kalamu indique quel service synchronise ce
dossier, quand le nom du dossier le dit, et rappelle que la copie contient tout : le texte de
vos sources, vos transcriptions et vos corrections, vos projets et votre dictionnaire. Dans un
dossier synchronisé, la copie est envoyée sur les serveurs du service, comme tout fichier que
vous y mettez ; Kalamu lui-même n’envoie rien et ne demande aucun compte. Cliquez sur
**Garder une copie là** pour accepter.

Ensuite, chaque jour où vous ouvrez Kalamu, la copie du jour la plus récente va dans un
dossier nommé `Kalamu safety copies`, à l’intérieur du dossier choisi, et la copie que Kalamu
y avait mise avant est supprimée une fois la nouvelle complète. Une seule copie y est gardée,
pour ménager l’espace de votre service ; Kalamu ne touche jamais aux autres fichiers de ce
dossier. Les Paramètres montrent le dossier, avec **Afficher dans l’Explorateur de fichiers**
(**Afficher dans le Finder** sur un Mac, **Afficher dans le gestionnaire de fichiers** sous Linux),
ainsi que la date et la taille de la copie présente.
Si le dossier est inaccessible (un disque débranché, un service déconnecté), les Paramètres le
disent, et Kalamu réessaie à sa prochaine ouverture ; de même quand la copie mise là avant ne
peut pas encore être supprimée, par exemple tant que son service de synchronisation l’utilise.
Aucune copie n’y va non plus si son
disque devait garder moins de 1 Go libre en plus de la copie, comme une petite clé USB : le
dossier reste choisi, et les Paramètres indiquent l’espace libre. Si vous supprimez vous-même
la copie de ce dossier, les Paramètres ne la montrent plus, et Kalamu y remet la copie la plus
récente à sa prochaine ouverture. **Ne plus garder de copie là** arrête tout ; la copie déjà
présente reste jusqu’à ce que vous la supprimiez.

Si un projet est gardé sur cet ordinateur, la copie à un second endroit est bloquée : une copie
contient tous les projets. Kalamu refuse donc un second endroit tant qu’un projet est gardé sur
cet ordinateur, et n’y envoie aucune copie tant qu’il l’est, en disant lequel. Les Paramètres
le disent dès que vous gardez un projet sur cet ordinateur, et dès qu’aucun projet ne l’est
plus, la copie la plus récente y retourne aussitôt.

### Ouvrir une copie venue d’un autre dossier

Sur un nouvel ordinateur, après une perte, installez Kalamu et laissez votre service de
synchronisation télécharger son dossier. Puis, dans **Paramètres › Stockage › Copies de sécurité**,
cliquez sur **Ouvrir une copie venue d’un autre dossier…** et choisissez la copie (un fichier nommé comme
`jobs-daily-2026-11-25-091204.sqlite`). Kalamu la copie à côté de ses propres copies et la
vérifie d’abord : un fichier qui n’est pas une copie de la base de données de Kalamu, une copie
faite par une version plus récente, ou une copie pas encore entièrement téléchargée est
refusé, et rien ne change. Une fois vérifiée, la copie apparaît comme *Venue d’un autre
dossier*, et Kalamu vous demande s’il faut l’ouvrir, comme le fait **Ouvrir cette copie…** :
Kalamu redémarre, et la base qu’elle remplace est gardée.

Depuis un terminal, `kalamu-cli copies` liste les copies, choisit le second endroit et fait venir
une copie : voyez [Les copies de sécurité](command-line-settings.md#copies-de-securite).

## Kalamu dit que sa base de données ne peut pas être lue

Si le fichier a été abîmé (une coupure de courant, un disque qui lâche), Kalamu le dit au
démarrage, avant d’ouvrir sa fenêtre, et propose **Ouvrir la copie**, avec la date de la copie,
ou, s’il n’y a pas encore de copie, **Démarrer avec une liste vide**. Dans les deux cas, le
fichier endommagé est gardé, jamais effacé, dans le dossier des copies que le message indique ;
**Quitter** ne change rien. Le message indique aussi le dossier des journaux de Kalamu, à
joindre à un [signalement](https://github.com/fmadore/Kalamu/issues).

Certains dégâts n’apparaissent que lorsque Kalamu vérifie tout le fichier, peu après son
ouverture : il vous demande alors s’il faut ouvrir à sa place la copie la plus récente, et
**Paramètres › Stockage › Copies de sécurité** le rappelle tant que ce n’est pas fait.

Si un traitement créé par une version plus récente de Kalamu ne peut pas être lu, il n’apparaît
pas dans la liste et il est signalé une fois au démarrage ; il est gardé tel quel.

## Un écran ne fonctionne plus

Kalamu affiche alors *Cet écran ne fonctionne plus* à sa place. Tout ce que vous avez
enregistré est conservé, et les traitements en cours continuent. Cliquez sur **Revenir en
arrière**, ou choisissez un autre écran dans la barre latérale ; si un écran ne marche
toujours pas, cliquez sur **Recharger la fenêtre**. Kalamu note ce qui s’est passé dans son
journal, sans rien du texte de vos documents : le dossier `logs` du dossier de données
qu’indiquent les Paramètres sous Windows, `~/Library/Logs/Kalamu` sur un Mac, et
`~/.local/state/kalamu` sous Linux. Joignez le
fichier de diagnostic quand vous signalez le problème.

## Signaler un problème

**Paramètres › À propos** propose **Signaler un problème**, qui ouvre les formulaires de GitHub
dans votre navigateur, et à côté **Enregistrer un fichier de diagnostic…**. Ce bouton
rassemble dans un seul fichier zip ce qui aide à trouver un bogue : les journaux des sept
derniers jours, ce que Kalamu a écrit s’il a planté (`panic.log`), les versions de Kalamu, de
votre système, de la vue web, de FFmpeg, de llama.cpp et de Tesseract, les modèles hors ligne
installés, les processeurs graphiques trouvés et celui choisi, vos réglages et, pour chaque serveur Ollama ajouté
qui répond, sa version et les modèles qu’il garde en mémoire avec leur taille. Avant
l’enregistrement, la fenêtre
liste chaque fichier qu’il contient et sa taille, et indique ce qui n’y figure jamais : ni vos
documents ni aucun texte lu dans ceux-ci, ni vos consignes et les réponses, ni vos clés d’API, ni
votre nom d’utilisateur, ni les noms et adresses de vos propres serveurs. Chaque chemin ne garde
que ses deux dernières parties : un dossier à votre nom n’y apparaît pas.

Cliquez sur **Enregistrer…**, choisissez où va le fichier, puis joignez-le à votre signalement
sur GitHub : le formulaire de bogue le demande, avec votre système (Windows x64, Windows ARM64,
macOS ou Linux) et la provenance de votre copie. Kalamu n’envoie rien lui-même, et enregistrer le
fichier ne coûte rien. Vous pouvez ouvrir le zip pour voir ce qu’il contient avant de le
joindre.

Depuis un terminal, `kalamu-cli diagnostics save` écrit le même fichier : voyez [Diagnostic et
version](command-line-settings.md#diagnostic-et-version).

## Questions

**Kalamu est-il vraiment gratuit ?** Oui : gratuit et libre, avec toutes ses fonctions. Vous
ne payez que le fournisseur d’IA que vous choisissez, si vous en choisissez un.

**Kalamu existe-t-il en français ?** L’interface est en anglais et en français. Les
documents peuvent être dans n’importe quelle langue que le modèle sait lire.

**Puis-je me fier au résultat ?** Autant que vous l’avez vérifié. Kalamu rend la vérification
rapide et en garde la trace ; il ne peut pas rendre un modèle fiable.

**Autre chose ?** Ouvrez un [ticket](https://github.com/fmadore/Kalamu/issues) sur GitHub, ou
cherchez un mot dans le **Glossaire** de l’application.
