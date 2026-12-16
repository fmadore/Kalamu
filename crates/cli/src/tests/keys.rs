//! `keys`, `keys save`, `keys test`, `keys remove`: a keychain in memory stands in for the
//! system's, which no test reads or writes, and the stand-in provider for the real service. A
//! key is checked as Settings checks it, read as typed (never an argument), never said back.

use std::collections::HashMap;
use std::sync::Mutex;

use super::*;
use crate::keys::{self as key_commands, KeyPlaces, Keychain, KeysAction};

#[derive(Default)]
struct InMemory {
    keys: Mutex<HashMap<ProviderId, String>>,
}

impl Keychain for InMemory {
    fn read(&self, provider: &ProviderId) -> Result<Option<String>, String> {
        Ok(self.keys.lock().unwrap().get(provider).cloned())
    }

    fn save(&self, provider: &ProviderId, key: &str) -> Result<(), String> {
        self.keys
            .lock()
            .unwrap()
            .insert(provider.clone(), key.to_string());
        Ok(())
    }

    fn remove(&self, provider: &ProviderId) -> Result<(), String> {
        self.keys.lock().unwrap().remove(provider);
        Ok(())
    }
}

fn no_env(_: &str) -> Option<String> {
    None
}

async fn keys(
    shell: &Shell,
    action: Option<KeysAction>,
    keychain: Option<&dyn Keychain>,
    typed: &str,
) -> Result<Code, CliError> {
    let given = CliKeys::given(&[("gemini", "test-key")]);
    let places = KeyPlaces {
        keychain,
        env: &no_env,
        keys: &given,
    };
    let typed = typed.to_string();
    let read = move |_: &str| Ok(typed.clone());
    key_commands::dispatch(shell, action, &places, &read, OUT).await
}

fn save(provider: &str) -> Option<KeysAction> {
    Some(KeysAction::Save {
        provider: provider.into(),
    })
}

#[tokio::test(flavor = "multi_thread")]
async fn a_key_is_saved_checked_tested_and_removed() {
    let f = Folder::new();
    let shell = f.shell();
    let chain = InMemory::default();
    let gemini = ProviderId::new("gemini");

    assert_eq!(
        keys(&shell, None, Some(&chain), "").await.unwrap(),
        Code::Done
    );
    // Saved as Settings saves it: without the spaces or the line end around it.
    keys(&shell, save("Gemini"), Some(&chain), "  my-gemini-key\n")
        .await
        .unwrap();
    assert_eq!(
        chain.read(&gemini).unwrap().as_deref(),
        Some("my-gemini-key")
    );

    // A key with a character no provider issues is refused, naming the character only.
    let refused = keys(&shell, save("gemini"), Some(&chain), "my-other\u{200B}key").await;
    let Err(e @ CliError::Usage(_)) = refused else {
        panic!("not refused: {refused:?}");
    };
    assert!(e.to_string().contains("U+200B"), "{e}");
    assert!(!e.to_string().contains("my-other"), "{e}");
    assert!(matches!(
        keys(&shell, save("gemini"), Some(&chain), "   ").await,
        Err(CliError::Usage(_))
    ));
    assert_eq!(
        chain.read(&gemini).unwrap().as_deref(),
        Some("my-gemini-key")
    );

    // Tested with the stand-in, which lists its model.
    let tested = keys(
        &shell,
        Some(KeysAction::Test {
            provider: "gemini".into(),
        }),
        Some(&chain),
        "",
    )
    .await;
    assert_eq!(tested.unwrap(), Code::Done);
    assert_eq!(f.calls(), 0, "listing models reads no page");

    keys(
        &shell,
        Some(KeysAction::Remove {
            provider: "gemini".into(),
        }),
        Some(&chain),
        "",
    )
    .await
    .unwrap();
    assert_eq!(chain.read(&gemini).unwrap(), None);
}

#[tokio::test(flavor = "multi_thread")]
async fn saving_is_refused_without_the_keychain_and_for_what_takes_no_key() {
    let f = Folder::new();
    let shell = f.shell();
    let chain = InMemory::default();
    // `--no-keychain`: nothing to save into, said plainly.
    let refused = keys(&shell, save("gemini"), None, "my-gemini-key").await;
    let Err(e @ CliError::Usage(_)) = refused else {
        panic!("not refused: {refused:?}");
    };
    assert!(e.to_string().contains("--no-keychain"), "{e}");
    assert!(matches!(
        keys(
            &shell,
            Some(KeysAction::Remove {
                provider: "gemini".into()
            }),
            None,
            ""
        )
        .await,
        Err(CliError::Usage(_))
    ));
    // An engine on this computer needs none; a provider the catalogue does not have is not
    // found.
    assert!(matches!(
        keys(&shell, save("tesseract"), Some(&chain), "k").await,
        Err(CliError::Usage(_))
    ));
    assert!(matches!(
        keys(&shell, save("nowhere"), Some(&chain), "k").await,
        Err(CliError::NotFound(_))
    ));
    assert!(chain.keys.lock().unwrap().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_test_without_a_key_says_where_to_put_one() {
    let f = Folder::new();
    let shell = f.shell();
    let places = KeyPlaces {
        keychain: None,
        env: &no_env,
        keys: &CliKeys::given(&[]),
    };
    let read = |_: &str| Ok(String::new());
    let refused = key_commands::dispatch(
        &shell,
        Some(KeysAction::Test {
            provider: "gemini".into(),
        }),
        &places,
        &read,
        OUT,
    )
    .await;
    let Err(e @ CliError::NotFound(_)) = refused else {
        panic!("not refused: {refused:?}");
    };
    assert!(e.to_string().contains("KALAMU_GEMINI_API_KEY"), "{e}");
}
