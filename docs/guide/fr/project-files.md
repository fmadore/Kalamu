---
title: Enregistrer et partager un projet
nav: Enregistrer et partager
lede: Un seul fichier contient tout un projet, pour l’emporter sur un autre ordinateur, partager la vérification avec un collègue ou le garder en lieu sûr.
description: Enregistrer un projet Kalamu dans un seul fichier, avec ses textes, corrections et descriptions, le vérifier, l’ouvrir ailleurs et retrouver des fichiers déplacés.
---

[English](../project-files.md)

## Enregistrer un projet dans un fichier

Sous **Projet**, **Enregistrer dans un fichier…** écrit tout le projet dans un seul fichier qui finit par `.kalamu`.

![Enregistrer ce projet dans un fichier : ce que le fichier contient, ce qu’il ne contient jamais, et sa taille](../images/fr/project-file.png)
*Ce qui entre dans un fichier de projet, et ce qui n’y entre jamais.*

| Dans le fichier | Laissé de côté |
| --- | --- |
| Le texte lu dans vos documents | Vos clés d’API, toujours |
| Vos corrections, et ce que vous avez marqué comme relu | Vos scans et vos enregistrements, sauf si vous cochez **Inclure les fichiers d’origine (numérisations, enregistrements)** |
| Les étiquettes, les descriptions et le dictionnaire | |
| La façon dont vous avez tourné, recadré ou partagé vos photos | |

Kalamu indique la taille qu’aura le fichier. Une fois écrit, il est relu et vérifié avant de prendre son nom : *Le projet est enregistré dans
… et vérifié : tout ce qu’il contient peut être ouvert.* Si quelque chose ne va pas, Kalamu dit quel document est en cause, ne garde rien à
moitié fait, et laisse tel quel le fichier que vous aviez enregistré auparavant.

Toute personne qui a le fichier peut lire tout ce qu’il contient. Prenez-en soin comme des documents eux-mêmes.

## Vérifier un fichier de projet

Avant de compter sur un tel fichier comme seule copie, ou de passer à un nouvel ordinateur, choisissez **Vérifier un fichier de projet…** dans
la liste des projets. Kalamu lit le fichier sur votre ordinateur sans l’ouvrir comme projet. Il dit d’abord si le fichier est complet, puis :

- quelle version de Kalamu l’a enregistré, et combien de documents et de traitements il contient ;
- si chaque texte corrigé et chaque fichier d’origine qui s’y trouvent sont intacts ;
- quels documents s’afficheront comme **Fichier introuvable** sur un autre ordinateur, parce que leurs fichiers n’y sont pas ;
- quels fichiers prendraient un autre nom ici, parce que le système refuse le leur.

Si une copie a été interrompue ou qu’un disque s’abîme, la vérification indique *Ce fichier est abîmé* et nomme la partie concernée.
Enregistrez-le de nouveau, ou demandez-le de nouveau.

## Ouvrir un fichier de projet

Sur l’autre ordinateur, avec Windows, macOS ou Linux, choisissez **Ouvrir un fichier de projet…** dans la liste des projets. Il s’ouvre comme un
nouveau projet, à côté des autres, et ne change rien à ce que vous avez déjà. Un fichier enregistré par une version plus récente de Kalamu est
refusé : mettez d’abord Kalamu à jour. Un fichier qui contient ce que Kalamu n’y enregistre jamais, comme un type de fichier qu’il ne sait pas
lire, est refusé aussi.

Si le fichier contient les scans et les enregistrements d’origine, Kalamu les copie dans son dossier de données, dans un dossier propre au
projet. **Supprimer le projet**, au bas du menu **Projet**, supprime ce dossier avec lui, avec les résultats que vos traitements y ont écrits,
et le dit avant que vous confirmiez. Les fichiers que vous gardez ailleurs ne sont jamais touchés.

Un document s’affiche comme **Fichier introuvable** quand son fichier, sur cet ordinateur, n’est pas celui qui a été lu, ou quand il se trouve
dans un dossier du réseau (`\\serveur\dossier`), tant que vous n’avez pas [indiqué où est le fichier](#retrouver-des-fichiers-introuvables). Un dossier du réseau depuis lequel vous
avez ouvert le fichier de projet est lu comme d’habitude.

Les traitements du projet continuent d’écrire leurs résultats à côté des originaux. Ceux qui écrivaient dans un dossier de l’autre ordinateur
écrivent dans le dossier propre au projet : **Afficher dans le dossier**, sur la page d’un traitement, l’ouvre.

Les réponses des modèles viennent avec le projet : ses traitements continuent, et leurs résultats s’exportent, sans rien payer de nouveau. Un
**Nouveau traitement** sur les mêmes documents interroge de nouveau son modèle, et vous le payez, car Kalamu ne peut pas savoir si c’est bien un
modèle qui a donné les réponses d’un fichier.

> Un fichier enregistré par Kalamu 1.10.0 peut ne pas contenir un texte corrigé lu par une analyse ou une traduction. Il s’ouvre quand même, et
> Kalamu nomme chaque texte manquant.

## Retrouver des fichiers introuvables

Un document affiche **Fichier introuvable** quand son fichier n’est plus là où il était : le projet vient d’un autre ordinateur sans ses
originaux, ou quelqu’un les a déplacés ou renommés. Ses résultats et vos corrections sont tous là, mais ses pages ne peuvent être ni affichées ni
relues tant que vous n’avez pas dit où sont les fichiers.

1. Sur la page du projet, cliquez sur **Retrouver les fichiers…**, puis sur **Choisir un dossier…**, et choisissez le dossier où se trouvent
   maintenant les fichiers, ou un dossier au-dessus.
2. Kalamu y cherche les fichiers dont le contenu est exactement le même, quel que soit leur nom. Un fichier renommé est retrouvé. Un fichier qui a
   le bon nom mais un autre contenu est listé à part, et n’est jamais utilisé.
3. Cliquez sur **Utiliser ces 3 fichiers** (le bouton donne le nombre). La relecture montre de nouveau leurs pages.

Kalamu ne fait que lire les fichiers pour les comparer. Il ne les déplace, ne les copie, ne les renomme ni ne les modifie jamais, et n’envoie rien.
Un très grand dossier n’est parcouru qu’en partie, et Kalamu le dit : choisissez-en un plus proche des fichiers.
