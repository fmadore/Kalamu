//! A passage or a region of a kept project's document asked of a model from the review: refused
//! before it is sent. One asked before its project was kept is in [`crate::tests::passages`].

use kalamu_core::{PassageAsk, ReadingTarget, RegionAsk};

use super::*;

#[tokio::test]
async fn a_passage_or_a_region_read_again_from_a_kept_project_is_refused() {
    let k = kept();
    let job =
        k.f.new_job(vec![k.f.pdf("entretien.pdf", 1)], &["fake-model"]);
    k.link(job.id);
    assert_eq!(k.f.run(job.id).await, JobStatus::Completed);
    k.keep(true);
    let calls = k.f.fake.calls();
    let passage = PassageAsk {
        id: "p1".into(),
        job_id: job.id,
        setup_id: job.setups[0].id,
        source_id: job.sources[0].id,
        index: 0,
        before: String::new(),
        passage: "fake-model".into(),
        after: String::new(),
        at: 0,
        provider: ProviderId::new("fake"),
        model: "fake-model".into(),
        preset_id: None,
    };
    refused(k.f.engine.ask_passage(passage).await);
    let region = RegionAsk {
        id: "r1".into(),
        job_id: job.id,
        source_id: job.sources[0].id,
        page: 1,
        half: None,
        x: 0.1,
        y: 0.1,
        width: 0.5,
        height: 0.2,
        region_id: "drawn-1".into(),
        target: ReadingTarget::Region,
        provider: ProviderId::new("fake"),
        model: "fake-model".into(),
        preset_id: None,
    };
    refused(k.f.engine.ask_region_reading(region).await);
    assert_eq!(k.f.fake.calls(), calls);
}
