#![allow(clippy::unwrap_used)]

use super::*;
use crate::llama::{Device, Run};

fn answered() -> Result<Run, RunError> {
    Ok(Run {
        text: "{}".into(),
        generated: Some(2),
        read: Some(10),
        elapsed: Duration::from_secs(1),
    })
}

fn failed() -> Result<Run, RunError> {
    Err(RunError::Failed("failed to parse grammar".into()))
}

fn host() -> LlamaHost {
    LlamaHost::new(
        Some(Llama::at(PathBuf::from("nowhere"))),
        vec![(Backend::Vulkan, Llama::at(PathBuf::from("nowhere")))],
        true,
        None,
        PathBuf::new(),
        PathBuf::new(),
    )
}

fn device(name: &str) -> Device {
    Device {
        id: "Vulkan0".into(),
        name: name.into(),
        memory_mib: 12288,
    }
}

#[test]
fn a_request_that_fails_everywhere_keeps_the_graphics_processor() {
    let host = host();
    let device = device("NVIDIA GeForce RTX 3060");
    let gpu = Placement::Vulkan(device.clone());
    let cpu = Placement::built_in();
    let graphics = host.graphics(&gpu).unwrap();
    graphics.listed(std::slice::from_ref(&device));
    let on_gpu = || graphics.placement(Some(&device)).is_some();

    // A failure there sends the request back, to run on the processor.
    let first = host.settle(&gpu, 1, failed(), Work::Request);
    assert!(
        matches!(first, Err(ProviderError::Transient(_))),
        "{first:?}"
    );
    assert!(!on_gpu());
    // Another request answered on the processor meanwhile tells nothing.
    assert!(host.settle(&cpu, 2, answered(), Work::Request).is_ok());
    assert!(!on_gpu());
    // The same request fails on the processor too: its own fault, the device comes back.
    let again = host.settle(&cpu, 1, failed(), Work::Request);
    assert!(matches!(again, Err(ProviderError::Other(_))), "{again:?}");
    assert!(on_gpu());

    // A page the processor reads where the device failed: given up for the session.
    let page = host.settle(&gpu, 3, failed(), Work::Page);
    assert!(matches!(page, Err(ProviderError::Transient(_))), "{page:?}");
    assert!(host.settle(&cpu, 3, answered(), Work::Page).is_ok());
    assert!(!on_gpu());
    assert_eq!(graphics.suspected(), None);
}

#[test]
fn a_hang_on_the_graphics_processor_gives_it_up_at_once_and_a_stop_never_does() {
    let host = host();
    let device = device("AMD Radeon RX 7800 XT");
    let gpu = Placement::Vulkan(device.clone());
    let graphics = host.graphics(&gpu).unwrap();
    graphics.listed(std::slice::from_ref(&device));
    let stopped = host.settle::<Run>(&gpu, 1, Err(RunError::Stopped), Work::Page);
    assert_eq!(stopped.unwrap_err(), ProviderError::Interrupted);
    assert!(graphics.placement(Some(&device)).is_some());
    let hung = host.settle::<Run>(
        &gpu,
        1,
        Err(RunError::Hung(Duration::from_secs(600))),
        Work::Page,
    );
    assert!(matches!(hung, Err(ProviderError::Transient(_))), "{hung:?}");
    assert!(graphics.placement(Some(&device)).is_none());
    assert_eq!(graphics.suspected(), None);
}

#[test]
fn a_failure_on_a_device_settings_has_left_tells_nothing_of_the_one_chosen() {
    let host = host();
    let radeon = Device {
        id: "Vulkan0".into(),
        name: "AMD Radeon RX 6600".into(),
        memory_mib: 8176,
    };
    let nvidia = Device {
        id: "Vulkan1".into(),
        name: "NVIDIA GeForce RTX 4070".into(),
        memory_mib: 12282,
    };
    let graphics = host.graphics(&Placement::Vulkan(nvidia.clone())).unwrap();
    graphics.listed(&[radeon.clone(), nvidia.clone()]);
    assert_eq!(
        host.graphics_processor().as_deref(),
        Some("NVIDIA GeForce RTX 4070")
    );
    assert_eq!(
        host.graphics_processors(),
        ["NVIDIA GeForce RTX 4070", "AMD Radeon RX 6600"]
    );
    // A page under way on the NVIDIA card while the Radeon is chosen.
    let planned = host.placement(&[Backend::Vulkan], false);
    assert_eq!(planned, Placement::Vulkan(nvidia.clone()));
    host.prefer_graphics_processor(Some("AMD Radeon RX 6600".into()));
    let now = host.placement(&[Backend::Vulkan], false);
    assert_eq!(now, Placement::Vulkan(radeon));
    assert_ne!(now, planned, "a page waiting for its turn is sent again");
    let hung = host.settle::<Run>(
        &planned,
        1,
        Err(RunError::Hung(Duration::from_secs(600))),
        Work::Page,
    );
    assert!(matches!(hung, Err(ProviderError::Transient(_))), "{hung:?}");
    assert_eq!(host.placement(&[Backend::Vulkan], false), now);
    // Turned off and on, the choice stays.
    host.use_graphics_processor(false);
    assert_eq!(
        host.placement(&[Backend::Vulkan], false),
        Placement::built_in()
    );
    host.use_graphics_processor(true);
    assert_eq!(host.placement(&[Backend::Vulkan], false), now);
}

/// A Mac's copy, or any without a graphics build: a choice saved elsewhere (a data folder
/// moved from a Windows PC) is kept but changes nothing, and nothing is offered.
#[test]
fn without_a_graphics_build_a_saved_choice_changes_nothing() {
    let host = LlamaHost::new(
        Some(Llama::at(PathBuf::from("nowhere"))),
        Vec::new(),
        true,
        Some("NVIDIA GeForce RTX 4070".into()),
        PathBuf::new(),
        PathBuf::new(),
    );
    host.find_graphics_processor();
    host.prefer_graphics_processor(Some("AMD Radeon RX 6600".into()));
    assert_eq!(
        host.placement(&[Backend::Vulkan], true),
        Placement::built_in()
    );
    assert!(host.graphics_processors().is_empty());
    assert_eq!(host.graphics_processor(), None);
}

/// The sweep runs on a blocking thread, never on the runtime's worker, where stopping a
/// helper would hold up every other task.
#[tokio::test]
async fn idle_sweeps_run_off_the_runtime_workers() {
    let worker = std::thread::current().id();
    let inner = Arc::new(Mutex::new(Vec::new()));
    let started = Mutex::new(false);
    sweep_every(
        &inner,
        &started,
        Duration::from_millis(10),
        |seen: &Mutex<Vec<std::thread::ThreadId>>| {
            lock(seen).push(std::thread::current().id());
        },
    );
    for _ in 0..500 {
        tokio::time::sleep(Duration::from_millis(10)).await;
        if !lock(&inner).is_empty() {
            break;
        }
    }
    let first = lock(&inner).first().copied();
    assert!(first.is_some_and(|thread| thread != worker), "{first:?}");
}

#[test]
fn the_same_request_has_the_same_fingerprint() {
    assert_eq!(
        fingerprint(&[b"glm-ocr", b"page"]),
        fingerprint(&[b"glm-ocr", b"page"])
    );
    assert_ne!(
        fingerprint(&[b"glm-ocr", b"page"]),
        fingerprint(&[b"glm-ocrp", b"age"])
    );
}
