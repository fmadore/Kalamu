//! What cannot be asked is refused with what to do, and its own exit code.

use super::*;

#[tokio::test(flavor = "multi_thread")]
async fn what_is_not_there_or_cannot_be_is_refused() {
    let mut d = Desk::new().await;
    let jobs = d.jobs();
    // A question nobody asked, by name.
    let (ended, _) = d.go_on(&["--question", "Is it stamped?"]).await;
    let refused = ended.unwrap_err();
    assert_eq!(refused.code(), Code::NotFound);
    assert!(refused.to_string().contains(QUESTION), "{refused}");
    // A collection that is not there.
    let (ended, _) = d.go_on(&["--collection", "Letters of 1933"]).await;
    assert_eq!(ended.unwrap_err().code(), Code::NotFound);
    // A pipeline that reads pages is given files, never texts.
    let reads = [
        "projects",
        "continue",
        PROJECT,
        "--pipeline",
        "Letters",
        "--read",
        "texts",
    ];
    let refused = d.cli(&reads).await.unwrap_err();
    assert_eq!(refused.code(), Code::Usage);
    assert!(refused.to_string().contains("text_extraction"), "{refused}");
    // A code too short to name a selection is not one.
    let short = &digest(&d.shown(&[]).await)[..6];
    let (ended, _) = d.go_on(&["--approve", short, "--leave-behind"]).await;
    assert_eq!(ended.unwrap(), Code::Waiting);
    // No selection went on yet.
    let none = ["projects", "continued", PROJECT, "abcdef12"];
    assert_eq!(d.cli(&none).await.unwrap_err().code(), Code::NotFound);
    assert_eq!(d.jobs(), jobs);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_model_with_no_key_is_said_before_anything_is_made() {
    let mut d = Desk::new().await;
    let Desk { f, model, .. } = d;
    drop(d.shell);
    d = Desk {
        shell: Shell::assemble(
            f.data(),
            None,
            Wiring {
                providers: Some(vec![model.clone()]),
                keys: Arc::new(CliKeys::given(&[])),
            },
        )
        .unwrap(),
        f,
        model,
        project: d.project,
        readings: d.readings,
    };
    let jobs = d.jobs();
    let shown = d.shown(&[]).await;
    assert_eq!(shown["blockers"][0]["kind"], "model", "{shown}");
    assert_eq!(shown["blockers"][0]["why"], "key_missing");
    let code = digest(&shown);
    let (ended, _) = d.go_on(&["--approve", &code, "--leave-behind"]).await;
    let refused = ended.unwrap_err();
    assert!(refused.to_string().contains("key"), "{refused}");
    assert_eq!(d.jobs(), jobs);
}
