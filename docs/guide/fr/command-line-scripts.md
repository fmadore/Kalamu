---
title: La ligne de commande dans des scripts
nav: Scripts
lede: Des lignes JSON qu’un script peut lire, des codes de sortie sur lesquels compter, des exemples en PowerShell et dans un shell POSIX, et ce que la ligne de commande ne fait pas encore.
description: "Utiliser kalamu-cli dans des scripts : --json et ses événements, les codes de sortie, des exemples en PowerShell et shell POSIX, et ce qui reste dans l’application."
---

[English](../command-line-scripts.md)

## Les lignes JSON (`--json`) {#lignes-json}

Avec `--json`, `kalamu-cli` écrit sur la sortie standard un objet JSON par ligne, chacun avec un
`event` qui dit de quoi il s’agit, au lieu de phrases. Rien d’autre n’y est écrit : un tube ou un
lecteur JSON reçoit des lignes propres. Avec `--json`, une commande ne pose jamais de question : là
où elle demanderait dans un terminal, elle refuse, alors passez `--allow-send` ou `--yes` là où vous
le voulez ([Ce que partagent toutes les commandes](command-line.md#ce-que-partagent-les-commandes)).

```bash
kalamu-cli --json run -p Lettres --allow-send --ceiling 5.00 --out resultats scans
```

Des lignes typiques sur la sortie standard :

```json
{"event":"job_created","job":"3f2a91c0-…","name":"Lettres","pipeline":"…","files":12,"estimate_usd":0.42}
{"event":"progress","progress":{"type":"piece_updated","job_id":"3f2a91c0-…","status":"done",…}}
{"event":"job_finished","job":{"id":"3f2a91c0-…","status":"completed","pieces_finished":48,"pieces_total":48,"pieces_failed":0,"cost_usd":0.39}}
```

Le `status` d’un traitement vaut `pending`, `running`, `paused`, `interrupted`, `completed`,
`completed_with_errors` ou `cancelled`. Un traitement lancé sans configuration porte
`"pipeline":null` ; celui que créent `interview`, `projects screen` ou `pseudonyms analyse` nomme
son `project` à la place, et celui que crée `projects continue` son `project`, sa `pipeline` et sa
`selection`.

**Les erreurs.** Une commande qui échoue écrit sa raison en une phrase sur la sortie d’erreur,
commençant par `kalamu-cli:`. Avec `--json`, elle écrit aussi une ligne `error` sur la sortie
standard, avec le même `message` et le `exit_code` sur lequel elle s’arrête :

```json
{"event":"error","message":"this job sends your files to Google Gemini, which you have not agreed to in Kalamu: run again with --allow-send to agree for this run","exit_code":4}
```

Donnez `RUST_LOG=warn` (ou `RUST_LOG=info`) pour afficher plus de diagnostics sur la sortie d’erreur.

### D’autres exemples {#autres-exemples}

`run --project` dit chaque document laissé de côté, le traitement lié et les titres que donne une
liste ; `run --library` dit le volume, l’avancement du téléchargement et les pages gardées :

```json
{"event":"left_out","document":"Entretien 9","why":"missing"}
{"event":"tied","job":"3f2a91c0-…","project":"…","collection":null,"documents":["…","…"]}
{"event":"titled","project":"…","documents":[{"document":"…","title":"Une attaque à Djibo"}]}
{"event":"library_progress","progress":{"done":12,"failed":0,"total":20}}
{"event":"library_fetched","folder":"…/libraries/5be1c0d2a9e3f417","pages":20,"failed":0,"stopped":false}
```

`decide --dry-run` écrit une ligne `file` par fichier, puis les nombres (`counts`). Quand plusieurs
questions trient les fichiers, `answers` porte ce que chacune a dit, `group` où toutes ensemble
placent le fichier, et `criteria` chaque question avec ses seuils et ses propres nombres :

```json
{"event":"file","group":"check","file":"article-012.txt","path":"…/presse/article-012.txt","source":"…","answers":[{"question":"in_five_countries","option":null,"value":0.94,"group":"kept","why":null},{"question":"pilgrimage","option":null,"value":0.52,"group":"check","why":"uncertain"}],"why":"uncertain","decision":null,"by_hand":false}
{"event":"counts","kept":212,"check":97,"set_aside":491,"together":"every","criteria":[{"question":"in_five_countries","option":null,"keep_at":0.7,"set_aside_below":0.3,"kept":388,"check":41,"set_aside":371},{"question":"pilgrimage","option":null,"keep_at":0.7,"set_aside_below":0.3,"kept":240,"check":133,"set_aside":427}]}
```

Avec `--turn` ou `--split-double-pages`, `pages_prepared` dit pour chaque fichier de combien de degrés ses
pages sont tournées (`null` sans `--turn`), et lesquelles sont lues comme deux :

```json
{"event":"pages_prepared","file":"IMG_0012.jpg","path":"…/scans/IMG_0012.jpg","turn":90,"split":[1]}
```

`run --dry-run` finit par une ligne `estimate`, et `text` écrit une ligne `text` par fichier :

```json
{"event":"estimate","name":"Lettres","pipeline":"…","files":12,"estimate_usd":0.42,"pace":"fast","needs_consent":["Google Gemini"],"estimate":{"rows":[…],"total_usd":0.42,"total_economy_usd":0.21}}
{"event":"text","job":"3f2a91c0-…","file":"lettre.pdf","source":"…","setup":"Gemini Helium","original":false,"text":"--- Page 1 ---\n\n…"}
```

`compare with`, `sample rest` et `sample compare` disent d’abord le prix, puis créent le traitement
comme `run` ; `compare diff` écrit une ligne avec les différences :

```json
{"event":"compare_estimate","job":"3f2a91c0-…","provider":"gemini","model":"gemini-4-carbon","files":1,"estimate_usd":0.02,"cached_pieces":3,"read_again_pieces":0,"retired":[],"needs_consent":[],"estimate":{"rows":[…],"total_usd":0.02,"total_economy_usd":0.01}}
{"event":"job_created","job":"9b1c22e4-…","name":"Lettres (compared)","from_job":"3f2a91c0-…","setups":["Gemini Helium","Gemini 4 Carbon"],"files":1,"estimate_usd":0.02}
{"event":"diff","job":"9b1c22e4-…","file":"lettre.pdf","setup":"Gemini Helium","with":"Gemini 4 Carbon","differences":1,"spans":[{"kind":"same","text":"Le gouverneur est "},{"kind":"removed","text":"venu"},{"kind":"added","text":"parti"}]}
```

Un PDF interrogeable, de l’ALTO ou du PAGE XML demandés ne sont écrits qu’à partir d’un modèle qui dit
où se trouve son texte sur la page. `not_written` nomme les autres sous `setups` ou, pour une
correction, les fichiers dont le texte est arrivé sans sa place sous `files` ; sans l’un ni l’autre, le
traitement n’a aucun de ces formats. `status` donne la même chose dans sa propre ligne :

```json
{"event":"not_written","formats":["alto"],"setups":["Gemini Helium"],"files":[]}
```

Une fois un traitement terminé, une ligne `warning` nomme chaque page à vérifier. Ce qui a été remarqué
est son `warning` :

- `truncated`, une réponse arrêtée avant sa fin, avec la raison sous `reason` : `limit`, `filter` ou `other`.
- `no_speakers`, `empty_transcript`, `bad_timestamps`.
- `wordless`, une transcription sans aucun mot pendant une minute ou plus, avec les moments sous
  `stretches` : chacun a son `from_ms` et son `to_ms`, comptés depuis le début de l’enregistrement.
- `untranslated`, une traduction qui rend son texte mot pour mot.
- `other_letters`, avec les mots sous `letters`, par alphabet.

`status` donne la même liste sous `warnings` :

```json
{"event":"warning","file":"dictionnaire.pdf","piece":"7","setup":"Soma-1X Lite","warning":"other_letters","letters":[{"alphabet":"cyrillic","words":["dáлары"],"more":0}],"message":"letters from another alphabet, to check against the source: Cyrillic in “dáлары”"}
```

Si vous utilisez `resume` ou `retry` pour une étape, la commande signale `job_finished` pour
ce traitement puis suit l’exécution jusqu’à la fin ou jusqu’à ce qu’elle vous attende. Les
étapes suivantes peuvent envoyer des fichiers aux fournisseurs que vous avez autorisés, à
leurs tarifs habituels. La dernière ligne `run_ended` et le code de sortie décrivent l’exécution.

`runs start`, `runs approve` et `runs resume` disent le démarrage de chaque étape, le `progress` de
son traitement avec l’exécution et l’étape, et finissent par une ligne `run_ended` :

```json
{"event":"step_started","run":"7c41e2d9-…","step":1,"job":"5d0b9e13-…"}
{"event":"run_ended","run":"7c41e2d9-…","name":"Carton 12","status":"needs_you","cost_usd":0.12,"steps":[{"step":1,"name":"Extract","state":"review","needs_you":true,"job":"5d0b9e13-…","error":null},{"step":2,"name":"Personnes et lieux","state":"waiting","needs_you":false,"job":null,"error":null}]}
```

`watch` dit ce qu’il surveille, puis les lignes de chaque `run` qu’il lance, et finit par ce qu’il a
fait. `run --only-new` nomme chaque fichier laissé de côté :

```json
{"event":"watching","folder":"…/scans","pipeline":"…","name":"Lettres","task":"text_extraction","models":["Gemini Helium"],"sends_to":["Google Gemini"],"results":null,"ceiling_usd":10.0,"already_there":3,"existing":false}
{"event":"already_in_job","file":"lettre.pdf","path":"…/scans/lettre.pdf","job":"3f2a91c0-…","status":"completed"}
{"event":"own_result","file":"lettre.txt","path":"…/scans/lettre.txt","written_from":"lettre.pdf"}
{"event":"not_read","file":"abime.pdf","path":"…/scans/abime.pdf","message":"…"}
{"event":"watch_ended","jobs":2,"files":5,"unfinished":0,"not_read":1,"waiting":0,"cost_usd":0.03}
```

Chaque changement des étapes d’une chaîne écrit `workflow_saved`, avec la chaîne et, pour chaque
étape, ce qu’elle peut lire (`inputs`) et si une étape suivante la lit (`read`) :

```json
{"event":"workflow_saved","workflow":{"id":"workflow-…","name":"Lire et lister","version":2,"steps":[…],"updated_at":1797434084},"steps":[{"inputs":[{"kind":"sources"}],"read":true},{"inputs":[{"kind":"sources"},{"kind":"step","step":0}],"read":false}]}
```

### Tous les événements, par commande {#evenements}

Plusieurs commandes partagent un événement : `progress` et `job_finished` viennent de toute commande
qui suit un traitement, `written` de toute commande qui écrit un fichier, et `error` de toute
commande qui échoue.

| Commande | Événements |
| --- | --- |
| `run` | `warning`, `set_aside`, `frozen`, `left_out`, `tied`, `titled`, `estimate`, `job_created`, `progress`, `job_finished`, `not_written`, puis avec `--make-project`, `project` et `collection`, avec `--library`, `library_volume`, `library_progress`, `library_failed`, `library_fetched`, `library_unread`, avec `--turn` ou `--split-double-pages`, `pages_prepared`, avec `--pages` ou `--bibliography-pages`, `pages_chosen`, avec `--only-new`, `already_in_job`, `own_result`, `not_read`, `nothing_new`, pour une décision rapide, `decision`, et avec `--wait-for-connection`, `waiting_for_connection` |
| `watch` | `watching`, `folder_gone`, `folder_back`, `waiting_for_kalamu`, `watch_ended`, et ceux de `run --only-new --wait-for-connection` |
| `resume`, `retry` | `progress`, `job_finished`, `not_written`, avec `--wait-for-connection`, `waiting_for_connection`, ainsi que `step_started` et `run_ended` pour l’exécution d’une chaîne |
| `pause`, `cancel` | `job_pausing`, `job_cancelling` |
| `decide` | `models_mixed`, `file`, `counts`, `applied`, `written` |
| `calibrate` | `file`, `threshold_sample`, `threshold_step`, `thresholds_measured`, `thresholds_suggested`, `sample_agreement`, `sample_disagreement`, `written` |
| `library` | `library_volume`, `library_collection`, `warning` |
| `jobs`, `status` | `job` |
| `rename`, `delete` | `renamed`, `deleted` |
| `text` | `text`, `decision` |
| `export` | `written`, `not_written` |
| `qda` | `left_out`, `written` |
| `compare with`, `projects compare` | `compare_estimate`, `selection_comparison`, `job_created`, `progress`, `job_finished`, `not_written` |
| `compare reviewed`, `scores`, `agreement`, `diff`, `diff-files` | `reviewed`, `scores`, `comparison`, `agreement`, `diff` |
| `sample rest`, `sample compare` | `rest_estimate`, `compare_estimate`, `job_created`, `progress`, `job_finished`, `not_written` |
| `sample review` | `review_sample`, `review_sample_removed` |
| `interview`, `projects screen`, `projects pseudonyms analyse` | `left_out`, `estimate`, `job_created`, `progress`, `job_finished` |
| `projects continue`, `continued` | `selection_preview`, `job_created`, `progress`, `job_finished` ; `selection`, `selection_record` |
| `units` | `unit`, `units`, `units_made`, `seed_problem`, `unit_removed`, `written` |
| `references` | `bibliography`, `cited_reference`, `cited_reference_gone`, `bibliographies`, `references_written` |
| `translation` | `translation_page`, `translation_checks`, `translation_checked`, `written` |
| `checks` | `check_set`, `check_set_saved`, `check_set_deleted`, `check_sets_exported`, `check_set_imported`, `check_preview`, `check_report`, `check_finding`, `check_set_detached`, `check_finding_decided`, `check_finding_reopened`, `written` |
| `transcripts` | `subtitles`, `not_read`, `imported`, `transcript`, `tied`, `titled`, `paired` |
| `ocr` | `ocr_xml`, `not_read`, `imported`, `tied`, `titled`, `paired` |
| `models` | `model`, `catalog` |
| `pipelines` | `pipeline`, `pipeline_saved`, `pipeline_deleted`, `pipeline_exported`, `pipeline_imported` |
| `prompts` | `prompt`, `prompt_saved`, `prompt_deleted`, `prompt_reset`, `prompts_exported`, `prompt_imported` |
| `questions` | `question_set`, `question_set_saved`, `question_set_deleted`, `question_sets_exported`, `question_set_imported` |
| `workflows` | `workflow`, `workflow_saved`, `workflow_deleted`, `workflow_exported`, `workflow_imported` |
| `runs` | `run`, `project`, `collection`, `left_out`, `pages_prepared`, `run_started`, `titled`, `step_started`, `progress`, `step_approved`, `run_resumed`, `run_ended`, `run_cancelled`, `run_deleted`, `job_step` |
| `projects` (ranger) | `project`, `project_view`, `document`, `collection`, `collected`, `uncollected`, `merged`, `renamed`, `deleted`, `tagged`, `untagged`, `tag_renamed`, `decided`, `titled`, `warning`, `not_read` |
| `projects new-files` | `project_folder`, `new_file`, `nothing_new`, `read_like` ; avec `add`, `document`, `not_read`, `warning` |
| `projects link`, `attach`, `detach`, `prefer` | `match`, `tied`, `untied`, `preferred` |
| `projects save`, `open`, `find-originals`, `memos`, `export` | `project_file_plan`, `project_file_check`, `project_opened`, `original_found`, `original_missing`, `relinked`, `memo`, `deleted`, `left_out`, `written` |
| `projects search`, `prepare-search`, `rebuild-search-index` | `search_document`, `search_done`, `search_prepared`, `search_index_rebuilt` |
| `projects concordance`, `quotation`, `check-draft`, `timeline` | `concordance_line`, `concordance_done`, `quotation_checked`, `quotations_done`, `timeline`, `written` |
| `projects reuse` | `reuse_passage`, `reuse_done`, `reuse_decided`, `reuse_decision`, `reuse_decisions_done`, `written` |
| `projects matrix`, `models` | `matrix`, `matrix_document`, `model_scores`, `written` |
| `projects meaning` | `meaning_status`, `meaning_model_chosen`, `meaning_progress`, `meaning_prepared`, `meaning_document`, `meaning_done`, `answer_estimate`, `answer`, `neighbour`, `meaning_space_removed` |
| `projects themes` | `theme`, `absent_guide_theme`, `theme_matrix`, `estimate`, `theme_synthesis`, `next_interview_brief`, `written` |
| `projects describe`, `references` | `description`, `match`, `several`, `document_alone`, `reference_alone`, `set_aside`, `references`, `filled`, `unfilled`, `reference_forgotten` |
| `projects dictionary` | `field`, `row`, `dictionary`, `evidence`, `entry`, `split`, `reviewed`, `apart`, `term_translated`, `glossary`, `written` ; `propose` et `proposals` : `estimate`, `job_created`, `request`, `proposal`, `entry`, `forgotten` |
| `projects pseudonyms` | `replacement`, `replacements`, `suggested`, `pseudonymised_copy`, `left_as_written`, `written` |
| `profiles` | `profile`, `profile_saved`, `profile_problem`, `profile_checked`, `profile_deleted`, `profile_shared`, `profile_imported`, `answer_field` |
| `settings` | `setting`, `setting_saved` |
| `keys` | `key`, `key_saved`, `key_works`, `key_removed` |
| `servers` | `server`, `server_found`, `found_model`, `model_tried`, `model_gone`, `model_left_out`, `server_saved`, `server_removed` |
| `ollama` | `ollama_here`, `ollama_memory`, `ollama_suggestion`, `pull_progress`, `pull_done`, `pull_stopped` |
| `offline` | `offline_engine`, `offline_model`, `offline_licence`, `offline_hardware`, `offline_processor`, `download_progress`, `model_downloaded`, `download_stopped`, `model_removed` |
| `spending` | `spending`, `spending_total`, `written` |
| `storage` | `storage`, `storage_part`, `storage_previous`, `storage_move_waiting`, `storage_move_failed`, `unused_results`, `unused_cleared`, `listening_cleared` |
| `copies` | `copy`, `copy_brought_in`, `second_place`, `second_place_checked`, `second_place_set`, `second_place_given_up` |
| `diagnostics` | `diagnostics_entry`, `written` |
| `about` | `about` |
| toute commande | `error` |

## Les codes de sortie {#codes-de-sortie}

Le code de sortie dit à un script comment la commande s’est terminée :

| Code | Signification |
| --- | --- |
| `0` | Terminé : le traitement est fini, ou la liste ou l’export a réussi. |
| `1` | Une erreur : la base de données, un fichier d’entrée, un traitement arrêté par une erreur (une clé d’API manquante, par exemple), un export qui n’a pas pu être écrit, ou un fichier de projet abîmé (`projects open --check`). |
| `2` | La commande ou ses arguments n’ont pas été compris, ou ce qu’elle demande ne peut pas se faire : un format qui ne produit aucun fichier pour ce traitement, un choix qu’un modèle n’accepte pas, des fichiers déjà là sans `--replace`, rien à supprimer sans `--yes`. |
| `3` | Le dossier des données est occupé (par Kalamu ou une autre commande `kalamu-cli`), attend un déplacement, ou est introuvable. Un `watch` attend de pouvoir l’utiliser. |
| `4` | L’envoi demande votre consentement : relancez avec `--allow-send` (ou `--yes`). |
| `5` | Refusé : un projet marqué **Garder sur cet ordinateur**. |
| `6` | Le traitement s’est terminé inachevé : des pages ou parties ont échoué, ou il a été annulé ; ou des fichiers n’ont pas pu être lus (`run --only-new`, `projects add` sur un dossier, `projects new-files add`, `transcripts check`, `ocr check`). |
| `7` | Le traitement est en pause : un plafond de dépense, son estimation, ou Kalamu l’a mis en pause (une connexion perdue, un disque trop plein). Un `watch` finit ainsi à son plafond, ou quand un traitement est en pause. |
| `8` | Introuvable : la configuration, le traitement, le modèle, le prompt, la tâche, le fichier ou le format d’export n’existe pas. |
| `9` | Kalamu vous attend : une exécution de chaîne, dont vous vérifiez une étape avant `runs approve` ; ou une sélection qui a changé depuis le code donné à `projects continue --approve`, montrée de nouveau avec son nouveau code. |
| `130` | Arrêté par <kbd>Ctrl</kbd>+<kbd>C</kbd> : le traitement est en pause et peut reprendre ; un téléchargement ou la récupération des pages d’une bibliothèque est arrêté, ce qui est arrivé étant gardé ; une réponse déjà demandée par un projet est gardée, et la redemander ne coûte rien ; rien n’est enregistré d’un serveur recherché ou essayé. Un `watch` finit toujours ainsi, ou de lui-même avec le code de ce qui l’a arrêté. |

## Exemples {#exemples}

### Un dossier de cartons, un traitement par carton {#un-traitement-par-carton}

Chaque sous-dossier de `cartons` est lu comme un traitement, qui porte son nom, avec ses résultats
dans un dossier du même nom. La boucle s’arrête au premier traitement qui ne se termine pas, et dit
pourquoi.

En PowerShell sous Windows :

```powershell
foreach ($carton in Get-ChildItem D:\cartons -Directory) {
    kalamu-cli run -p Lettres --name $carton.Name --out "D:\resultats\$($carton.Name)" --allow-send $carton.FullName
    switch ($LASTEXITCODE) {
        0 { continue }
        7 { Write-Host "$($carton.Name) : en pause à son plafond ; reprenez-le avec un plafond plus élevé"; return }
        default { Write-Host "$($carton.Name) : terminé avec le code $LASTEXITCODE"; return }
    }
}
```

En bash ou zsh sous macOS et Linux :

```bash
for carton in cartons/*/; do
  nom=$(basename "$carton")
  kalamu-cli run -p Lettres --name "$nom" --out "resultats/$nom" --allow-send "$carton"
  code=$?
  case $code in
    0) ;;
    7) echo "$nom : en pause à son plafond ; reprenez-le avec un plafond plus élevé"; break ;;
    *) echo "$nom : terminé avec le code $code"; break ;;
  esac
done
```

### Des milliers d’articles triés, puis ceux gardés lus {#trier-puis-lire}

Une liste de nouveaux articles, un par ligne, est triée par une décision rapide pour un projet,
selon deux de ses questions, puis ceux qui sont gardés sont lus par une configuration. Rien n’est
recopié à la main, sauf l’identifiant du traitement :

```bash
kalamu-cli run --task quick_decision --questions "Presse" --files-from nouveaux-articles.txt \
    --project presse --make-project --collection "Décembre" --out tri
kalamu-cli decide 3f2a91c0 --question in_five_countries --question pilgrimage \
    --keep-at 0.7 --set-aside-below 0.3
kalamu-cli decide 3f2a91c0 --question in_five_countries --question pilgrimage \
    --keep-at 0.7 --set-aside-below 0.3 --list kept --out gardes.txt
kalamu-cli run -p "Analyse complète" --files-from gardes.txt --project presse
```

En PowerShell, finissez une ligne qui continue par un accent grave (`` ` ``) au lieu de `\`. Le premier
`decide` étiquette les documents et écrit le mémo ; le second ne fait que lister. Dans un script
relancé, ajoutez `--replace` après `--out gardes.txt` : sinon, une liste déjà là n’est pas
remplacée.

### Un dossier surveillé dès l’ouverture de la session {#surveille-des-louverture}

Pour que les numérisations soient lues dès que l’ordinateur est allumé, confiez
[`watch`](command-line-jobs.md#watch) à ce qui lance des programmes à l’ouverture de votre session : le
Planificateur de tâches sous Windows, un LaunchAgent sous macOS, un service utilisateur de systemd sous
Linux. Écrivez chaque chemin en entier, celui de `kalamu-cli` compris, ajoutez `--existing` pour ce qui
est arrivé quand aucune surveillance ne tournait, et `--allow-send`, car personne n’est là pour
répondre :

```bash
/chemin/complet/kalamu-cli watch /chemin/complet/scans -p Lettres --existing --allow-send --ceiling 10
```

### Lire les lignes JSON {#lire-les-lignes-json}

Les traitements arrêtés avant la fin, d’après `jobs --json`, en PowerShell :

```powershell
kalamu-cli --json jobs | ConvertFrom-Json |
    Where-Object { $_.event -eq 'job' -and $_.job.status -in 'paused', 'interrupted', 'completed_with_errors' } |
    ForEach-Object { "{0}  {1}  {2}" -f $_.job.id, $_.job.status, $_.job.name }
```

Dans un shell POSIX avec [jq](https://jqlang.org/), ceci garde l’identifiant du traitement qu’a
créé une exécution, pour l’exporter ensuite :

```bash
job=$(kalamu-cli --json run -p Lettres --allow-send --out resultats scans \
      | jq -r 'select(.event == "job_created") | .job')
kalamu-cli export "$job" page-xml --to resultats
```

Pour écrire par-dessus les fichiers d’un export précédent dans le même dossier, ajoutez `--replace`.

## Pas dans cette version {#pas-dans-cette-version}

Ceci reste dans l’application de bureau :

- Ce qui est par nature un écran : la relecture et son lecteur, les zones tracées sur une page, la
  correction d’un texte, la carte des documents d’un projet.
- La préparation d’une photo (la tourner, la recadrer, la pliure) : `run` la lit telle que vous l’avez
  préparée dans l’application.
- Les limites et les prix d’un modèle de serveur, réglés sous **Plus de choix**.
- Déplacer le dossier des données, et ouvrir une copie de sécurité à la place de la base des
  traitements.

[Ce que la ligne de commande sait faire](https://github.com/fmadore/Kalamu/blob/main/docs/command-line-parity.md),
à côté de l’application, est listé fonctionnalité par fonctionnalité dans le dépôt (en anglais).
