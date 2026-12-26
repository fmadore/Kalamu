//! A server of the researcher's own under the search by meaning (#373): its embedder and models
//! handed in while the app runs and taken away again, consent asked only on the network and
//! withdrawn with a changed address, a running preparation holding its server, and a model
//! pulled again under its name kept in a space of its own.

#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use kalamu_core::test_support::FakeEmbedder;
use kalamu_core::{EmbedLimits, EmbeddingModel, EmbeddingRunState, ProviderId, Reach};

use super::super::tests::{ask, fixture};
use super::*;

const SERVER: &str = "own-0000abcd";
const MODEL: &str = "embeddinggemma:latest";
const DIGEST: &str = "85462619ee721b466c5927d109d4cb765861907d5417b9109caebc4e614679f1";

fn server_model(local: bool) -> EmbeddingModel {
    EmbeddingModel {
        id: MODEL.into(),
        provider: ProviderId::new(SERVER),
        name: MODEL.into(),
        dimensions: vec![64],
        max_chars: 1000,
        input_price: None,
        local,
        multilingual: false,
    }
}

/// A server reached at `reach`, handed to the search by meaning as the shell hands it, with
/// its model added to those the catalogue lists.
fn add_server(meaning: &Meaning, reach: Reach) -> Arc<FakeEmbedder> {
    let server = Arc::new(FakeEmbedder::local(
        SERVER,
        EmbedLimits {
            texts: 2,
            chars: 1000,
        },
    ));
    server.set_reach(reach);
    server.set_version(Some(DIGEST));
    meaning.set_server_embedders(vec![server.clone()]);
    let mut models = read(&meaning.models).clone();
    models.push(server_model(reach == Reach::ThisComputer));
    meaning.set_models(models);
    server
}

fn choose(meaning: &Meaning, project: ProjectId) {
    meaning
        .choose(project, &ProviderId::new(SERVER), MODEL)
        .unwrap();
}

#[tokio::test]
async fn a_server_added_while_the_app_runs_is_offered_and_its_removal_keeps_the_vectors() {
    let f = fixture(3);
    assert!(f.meaning.models().iter().all(|m| m.id != MODEL));
    let server = add_server(&f.meaning, Reach::ThisComputer);
    assert!(f.meaning.models().iter().any(|m| m.id == MODEL));

    // On this computer: nothing to agree to, nothing to pay.
    choose(&f.meaning, f.project);
    let run = f.prepare().await.unwrap();
    assert_eq!(run.state, EmbeddingRunState::Done);
    assert_eq!((run.chunks, run.cost_usd), (3, None));
    assert_eq!(run.space.model, "embeddinggemma:latest@85462619ee72");
    assert!(server.calls().iter().all(|c| !c.keyed));
    let map = f.meaning.map(f.project).unwrap();

    // The server removed: its model is no longer offered, as a retired cloud model; what it
    // made is kept, the map still drawn from it, and nothing more is sent.
    f.meaning.set_server_embedders(Vec::new());
    let models: Vec<EmbeddingModel> = f
        .meaning
        .models()
        .into_iter()
        .filter(|m| m.id != MODEL)
        .collect();
    f.meaning.set_models(models);
    let status = f.meaning.status(f.project).unwrap();
    assert!(status.model.is_none());
    assert!(status.models.iter().all(|m| m.id != MODEL));
    assert_eq!(status.spaces.len(), 1);
    assert_eq!(f.meaning.map(f.project).unwrap(), map);
    assert!(matches!(
        f.meaning.check(f.project),
        Err(MeaningError::UnknownModel(_))
    ));
    assert!(matches!(
        f.meaning.search(f.project, ask("mosque")).await,
        Err(MeaningError::UnknownModel(_))
    ));
}

#[tokio::test]
async fn a_server_on_the_network_is_agreed_to_and_asked_again_when_it_moves() {
    let f = fixture(2);
    let server = add_server(&f.meaning, Reach::Network);
    choose(&f.meaning, f.project);
    assert!(matches!(
        f.meaning.check(f.project),
        Err(MeaningError::NoConsent(_))
    ));
    f.meaning.consent(f.project).unwrap();
    let run = f.prepare().await.unwrap();
    assert_eq!(run.state, EmbeddingRunState::Done);
    // Not priced: someone else's machine may cost something.
    assert_eq!(run.cost_usd, None);
    let status = f.meaning.status(f.project).unwrap();
    assert!(status.estimated_cost_usd.is_none());
    // The consent was carried to the space the version gave.
    assert!(status.choice.unwrap().consented_at.is_some());

    // Its address changed: asked again before anything more is sent, in the space chosen and
    // in the one its version gave.
    assert_eq!(
        f.meaning.forget_consent(&ProviderId::new(SERVER)).unwrap(),
        2
    );
    assert!(matches!(
        f.meaning.search(f.project, ask("mosque")).await,
        Err(MeaningError::NoConsent(_))
    ));
    assert!(
        server
            .calls()
            .iter()
            .all(|c| c.role == kalamu_core::EmbedRole::Passage)
    );
}

/// Consent given for now, by whoever holds it, goes with the recorded one when the server
/// moves; and with the project to the space a model pulled again gives, for as long as it is
/// held.
#[tokio::test]
async fn consent_for_now_to_a_server_follows_its_model_and_ends_when_it_moves() {
    let f = fixture(2);
    let server = add_server(&f.meaning, Reach::Network);
    choose(&f.meaning, f.project);
    let agreed = f.meaning.consent_for_now(f.project).unwrap();
    // The version the server gives puts the project in another space than the one agreed to.
    f.prepare().await.unwrap();
    server.set_version(Some("0123456789abcdef0123"));
    f.prepare().await.unwrap();
    assert!(f.meaning.search(f.project, ask("mosque")).await.is_ok());
    let choice = f.meaning.status(f.project).unwrap().choice.unwrap();
    assert_eq!(choice.space.model, "embeddinggemma:latest@0123456789ab");
    assert!(choice.consented_at.is_none(), "recorded in none of them");
    drop(agreed);
    assert!(matches!(
        f.meaning.search(f.project, ask("mosque")).await,
        Err(MeaningError::NoConsent(_))
    ));

    // Its address changed under a command still running: asked again at once.
    let _held = f.meaning.consent_for_now(f.project).unwrap();
    assert!(f.meaning.search(f.project, ask("mosque")).await.is_ok());
    f.meaning.forget_consent(&ProviderId::new(SERVER)).unwrap();
    assert!(matches!(
        f.meaning.search(f.project, ask("mosque")).await,
        Err(MeaningError::NoConsent(_))
    ));
}

#[tokio::test]
async fn a_model_pulled_again_under_its_name_is_prepared_again_apart() {
    let f = fixture(3);
    let server = add_server(&f.meaning, Reach::ThisComputer);
    choose(&f.meaning, f.project);
    f.prepare().await.unwrap();
    let found = f.meaning.search(f.project, ask("mosque")).await.unwrap();
    assert!(!found.documents.is_empty());
    let questions = server.calls().len();

    // Pulled again: the question is not compared with the old vectors.
    server.set_version(Some("0123456789abcdef0123"));
    let err = f
        .meaning
        .search(f.project, ask("mosque"))
        .await
        .err()
        .unwrap();
    assert_eq!(err.code(), "meaning.model_changed");
    assert_eq!(server.calls().len(), questions, "nothing embedded for it");
    // The project moved to the new version's space: everything to prepare, as a preparation
    // out of date says it.
    let status = f.meaning.status(f.project).unwrap();
    let choice = status.choice.unwrap();
    assert_eq!(choice.space.model, "embeddinggemma:latest@0123456789ab");
    assert!(status.model.is_some(), "still the model offered");
    let counts = status.counts.unwrap();
    assert_eq!((counts.prepared, counts.chunks), (0, 3));
    let run = f.prepare().await.unwrap();
    assert_eq!(run.space, choice.space);
    assert_eq!(run.chunks, 3);
    // Both versions' vectors are kept, each in its own space, never mixed.
    let spaces = f.meaning.status(f.project).unwrap().spaces;
    assert_eq!(spaces.len(), 2);
    assert!(spaces.iter().all(|s| s.chunks == 3));
    assert!(f.meaning.search(f.project, ask("mosque")).await.is_ok());

    // Choosing the model again after another one comes back to the space last prepared.
    f.choose("offline");
    choose(&f.meaning, f.project);
    let back = f.meaning.status(f.project).unwrap().choice.unwrap();
    assert_eq!(back.space.model, "embeddinggemma:latest@0123456789ab");
}

#[tokio::test]
async fn a_preparation_running_holds_its_server_s_model() {
    let f = fixture(4);
    let server = add_server(&f.meaning, Reach::ThisComputer);
    choose(&f.meaning, f.project);
    let ready = f.meaning.check(f.project).unwrap();
    assert_eq!(
        f.meaning.models_in_use(&ProviderId::new(SERVER)),
        [MODEL.to_string()]
    );
    assert!(
        f.meaning
            .models_in_use(&ProviderId::new("cloud"))
            .is_empty()
    );
    f.meaning.clone().run(ready).await.unwrap();
    assert!(f.meaning.models_in_use(&ProviderId::new(SERVER)).is_empty());
    assert_eq!(server.passages().len(), 4);
}
