use std::time::Duration;

use gateway_model::{Model, ModelError, Prompt};
use model_http::{HttpModel, Provider};

use crate::server::{Answer, Server};
use crate::wire::{PROVIDERS, reply};
use crate::{ask, good_json, prompt, settings};

const CEILING: usize = 2 * 1024 * 1024;
const FAR_PAST: usize = 16 * 1024 * 1024;

/// A good Ollama reply, packed with gzip.
const PACKED: &[u8] = &[
    0x1f, 0x8b, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0x4d, 0x8e, 0xb1, 0x0e, 0x83, 0x30,
    0x0c, 0x44, 0xff, 0xc5, 0x73, 0x18, 0x50, 0x87, 0x4a, 0xfc, 0x4a, 0x53, 0xa1, 0x08, 0x2c, 0x84,
    0x9a, 0xd8, 0x69, 0x6c, 0x28, 0x08, 0xe5, 0xdf, 0x6b, 0xca, 0xd2, 0xed, 0x9d, 0xef, 0xe4, 0xbb,
    0x03, 0x12, 0x8f, 0x18, 0xa1, 0x83, 0x40, 0xf2, 0xc1, 0x32, 0xd3, 0xd4, 0x5c, 0x17, 0x07, 0x09,
    0x45, 0xc2, 0x84, 0xd0, 0x1d, 0x50, 0x38, 0xe2, 0x99, 0x11, 0x99, 0x45, 0x03, 0xa9, 0xb9, 0x03,
    0x93, 0xa2, 0x51, 0x07, 0x87, 0x87, 0xf7, 0x82, 0xa2, 0x33, 0x93, 0x78, 0xe8, 0x1e, 0xa6, 0x15,
    0x37, 0x35, 0xf4, 0x50, 0x30, 0xc7, 0xbd, 0x49, 0xa1, 0xbc, 0xb0, 0x34, 0x71, 0xa7, 0xcd, 0x83,
    0xf3, 0x90, 0xed, 0xad, 0xd9, 0x37, 0xc3, 0x88, 0x2b, 0xc6, 0x5f, 0x14, 0x83, 0xec, 0x1e, 0xea,
    0xb3, 0x42, 0x75, 0x30, 0x32, 0x59, 0xa1, 0x96, 0x05, 0x2f, 0xee, 0x8b, 0xd9, 0x4c, 0xd6, 0x26,
    0xca, 0xd9, 0xea, 0x73, 0xe1, 0x94, 0xb5, 0xc7, 0x35, 0xc4, 0x7e, 0xe0, 0xe5, 0x1c, 0xd2, 0xb6,
    0x0e, 0xfe, 0xf5, 0xbd, 0x7e, 0x01, 0x37, 0xd0, 0xb2, 0x07, 0xde, 0x00, 0x00, 0x00,
];

/// The good reply of a provider with `pad` spaces behind it, which JSON allows.
fn padded(provider: Provider, pad: usize, ends: bool) -> Answer {
    let Answer::Reply { body, .. } = reply(provider, &good_json()) else {
        panic!("a reply");
    };
    Answer::Long {
        status: 200,
        headers: Vec::new(),
        start: body.into_bytes(),
        pad,
        ends,
    }
}

#[tokio::test]
async fn a_reply_past_the_limit_is_cut_off() {
    for wire in PROVIDERS {
        let server = Server::start(padded(wire.provider, 256 * 1024, true));
        let failed = ask(settings(wire.provider, &server.url)).await;
        assert_eq!(failed, Err(ModelError::CutOff), "{:?}", wire.provider);
    }
}

#[tokio::test]
async fn a_long_reply_within_the_limit_works() {
    for wire in PROVIDERS {
        let server = Server::start(padded(wire.provider, 64 * 1024, true));
        let done = ask(settings(wire.provider, &server.url)).await;
        assert_eq!(done.expect("a reply").json, good_json());
    }
}

#[tokio::test]
async fn the_limit_grows_with_the_tokens_up_to_a_ceiling() {
    let many = Prompt::new("r".into(), "i".into(), prompt().shape().clone(), u32::MAX);
    let many = many.expect("a good prompt");
    for (pad, fits) in [(CEILING - 1024, true), (CEILING, false)] {
        let server = Server::start(padded(Provider::Ollama, pad, true));
        let model = HttpModel::new(settings(Provider::Ollama, &server.url));
        let done = model.expect("good settings").complete(&many).await;
        assert_eq!(done.is_ok(), fits, "{pad}");
    }
}

#[tokio::test]
async fn a_body_without_an_end_stops_by_size() {
    for wire in PROVIDERS {
        let server = Server::start(padded(wire.provider, FAR_PAST, false));
        let mut asked = settings(wire.provider, &server.url);
        asked.longest_wait = Duration::from_secs(8);
        assert_eq!(ask(asked).await, Err(ModelError::CutOff));
    }
}

#[tokio::test]
async fn a_long_error_body_is_not_read_to_its_end() {
    for wire in PROVIDERS {
        let server = Server::start(Answer::Long {
            status: 401,
            headers: Vec::new(),
            start: Vec::new(),
            pad: FAR_PAST,
            ends: true,
        });
        let failed = ask(settings(wire.provider, &server.url)).await;
        assert_eq!(failed, Err(ModelError::KeyRefused));
        let wrote = server.wrote().await;
        assert!(wrote < FAR_PAST / 2, "{wrote}");
    }
}

#[tokio::test]
async fn a_packed_body_is_not_opened() {
    let server = Server::start(Answer::Long {
        status: 200,
        headers: vec![("content-encoding", "gzip".to_string())],
        start: PACKED.to_vec(),
        pad: 0,
        ends: true,
    });
    let failed = ask(settings(Provider::Ollama, &server.url)).await;
    assert_eq!(failed, Err(ModelError::Rejected { status: None }));
    assert_eq!(server.requests()[0].header("accept-encoding"), None);
}
