//! A quick decision is work that leaves the computer like any other: refused for a kept
//! project's documents on a provider that is not on this computer.

use super::super::decisions::{decision_job, page_questions};
use super::*;

#[tokio::test]
async fn a_quick_decision_on_a_kept_project_is_refused_with_a_cloud_set_up() {
    let k = kept();
    let page = k.f.pdf("page.pdf", 1);
    k.add(&page);
    k.keep(true);
    let said = refused(
        k.f.engine
            .create_job(decision_job(vec![page.clone()], page_questions())),
    );
    assert!(said.contains("Choose an engine on this computer"), "{said}");
    assert!(k.f.store.list_jobs().unwrap_or_default().is_empty());

    k.keep(false);
    assert!(
        k.f.engine
            .create_job(decision_job(vec![page], page_questions()))
            .is_ok()
    );
}

/// A quick decision on the server's decision model, for `sources`.
fn on_the_server(sources: Vec<SourceFile>) -> NewJob {
    let mut job = decision_job(sources, page_questions());
    job.setups[0].provider = ProviderId::new(SERVER);
    job.setups[0].model = "decides-only".into();
    job
}

#[tokio::test]
async fn a_server_on_this_computer_decides_on_a_kept_project_s_pages() {
    let s = with_server(Reach::ThisComputer, "http://localhost:11434");
    let job = s
        .engine
        .create_job(on_the_server(vec![s.scan.clone()]))
        .unwrap_or_else(|e| panic!("a server on this computer: {e}"));
    let mut events = s.engine.subscribe();
    s.engine.start(job.id).unwrap_or_else(|e| panic!("{e}"));
    loop {
        match tokio::time::timeout(Duration::from_secs(10), events.recv()).await {
            Ok(Ok(ProgressEvent::JobFinished { status, .. })) => {
                assert_eq!(status, JobStatus::Completed);
                break;
            }
            Ok(Ok(_)) => {}
            other => panic!("no JobFinished event: {other:?}"),
        }
    }
    // The page went as a picture, the server's model taking no PDF.
    assert_eq!(s.own.calls.load(Ordering::SeqCst), 1);
    assert_eq!(s.own.sent(), ["image/png"]);
}

#[tokio::test]
async fn a_server_on_the_network_or_through_a_tunnel_is_refused_a_kept_project_s_decision() {
    let s = with_server(Reach::Network, "http://192.168.1.20:11434");
    let said = refused(s.engine.create_job(on_the_server(vec![s.scan.clone()])));
    assert!(said.contains("Office Mac"), "{said}");
    assert_eq!(s.own.calls.load(Ordering::SeqCst), 0);

    // The real provider at a tunnel's end said to lead to another computer: refused, unasked.
    let mut ticked = super::tunnel(true);
    ticked.models[0].id = "decides-only".into();
    let ticked = Arc::new(kalamu_providers::own::OwnServer::new(
        kalamu_providers::client(),
        ticked,
    ));
    let s = with_provider(
        ticked,
        Own::new(Reach::Network, "http://localhost:11435", false),
        "http://localhost:11435",
    );
    let said = refused(s.engine.create_job(on_the_server(vec![s.scan.clone()])));
    assert!(said.contains("Office Mac"), "{said}");
}
