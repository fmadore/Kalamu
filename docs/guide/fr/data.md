---
title: Vos données et leurs copies de sécurité
nav: Données et copies
lede: Où Kalamu garde votre travail, comment le déplacer et comment le retrouver.
description: Ce que Kalamu garde sur votre ordinateur et la place que cela prend, déplacer le dossier des données, et retrouver votre travail depuis une copie de sécurité.
---

[English](../data.md)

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
