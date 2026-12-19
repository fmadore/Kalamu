//! Kalamu's shared loopback `llama-server` runner and blocking HTTP/1.1 client, shared by the
//! offline OCR models (`vision`), offline language models (`llm`), offline decision models
//! (`decide`), and multimodal local embeddings (`embed::media`).

pub(crate) mod http;
pub(crate) mod server;

pub(crate) use http::Reply;
pub(crate) use server::Server;
