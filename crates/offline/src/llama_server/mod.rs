//! Kalamu's shared loopback `llama-server` runner, its blocking HTTP/1.1 client, the slot that
//! keeps one warm (`warm.rs`), the steps of a piece before it (`run.rs`) and what the chat
//! features share (`chat.rs`), shared by the
//! offline OCR models (`vision`), offline language models (`llm`), offline decision models
//! (`decide`), and multimodal local embeddings (`embed::media`).

pub(crate) mod chat;
pub(crate) mod http;
pub(crate) mod run;
pub(crate) mod server;
pub(crate) mod warm;

pub(crate) use http::Reply;
pub(crate) use run::{off_the_runtime, same_device, take_turn, version_of};
pub(crate) use server::Server;
pub(crate) use warm::{Wanted, Warm};
