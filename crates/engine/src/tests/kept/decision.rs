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
