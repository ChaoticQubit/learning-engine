use std::time::{Duration, SystemTime, UNIX_EPOCH};

use gateway_model::ModelError;
use model_http::Provider;
use serde_json::{Value, json};

use crate::server::{Answer, Server};
use crate::wire::{PROVIDERS, reply};
use crate::{ask, good_json, settings};

/// Asks once, and checks that a failure is not followed by a second request.
async fn failure(provider: Provider, answer: Answer) -> ModelError {
    let server = Server::start(answer);
    let failed = ask(settings(provider, &server.url))
        .await
        .expect_err("a failure");
    assert_eq!(server.requests().len(), 1);
    failed
}

fn ended(provider: Provider, reason: Value, content: Value) -> Answer {
    let body = match provider {
        Provider::Anthropic => json!({
            "id": "1", "type": "message", "role": "assistant", "model": "m",
            "content": content.as_str().map_or(json!([]), |text| {
                json!([{"type": "text", "text": text}])
            }),
            "stop_reason": reason,
            "usage": {"input_tokens": 1, "output_tokens": 1},
        }),
        Provider::Ollama => json!({
            "model": "m", "done": true, "done_reason": reason,
            "message": {"role": "assistant", "content": content},
        }),
        _ => json!({
            "id": "1", "model": "m",
            "choices": [{
                "index": 0, "finish_reason": reason,
                "message": {"role": "assistant", "content": content},
            }],
        }),
    };
    Answer::json(200, &body)
}

#[tokio::test]
async fn only_a_finished_reply_is_good() {
    use ModelError::{BadReply, CutOff, Refused};
    use Provider::{Anthropic, Ollama, OpenAi};
    let text = || json!(good_json());
    for (provider, reason, content, wanted) in [
        (Anthropic, json!("refusal"), text(), Refused),
        (Anthropic, json!("refusal"), Value::Null, Refused),
        (OpenAi, json!("content_filter"), Value::Null, Refused),
        (Anthropic, json!("max_tokens"), text(), CutOff),
        (OpenAi, json!("length"), text(), CutOff),
        (Ollama, json!("length"), text(), CutOff),
        (Anthropic, json!("pause_turn"), text(), BadReply),
        (
            Anthropic,
            json!("schema_enforcement_failed"),
            text(),
            BadReply,
        ),
        (OpenAi, json!("tool_calls"), text(), BadReply),
        (OpenAi, Value::Null, text(), BadReply),
        (Ollama, json!("load"), text(), BadReply),
        (Anthropic, json!("end_turn"), Value::Null, BadReply),
        (OpenAi, json!("stop"), Value::Null, BadReply),
    ] {
        let got = failure(provider, ended(provider, reason.clone(), content)).await;
        assert_eq!(got, wanted, "{provider:?} {reason}");
    }
}

#[tokio::test]
async fn a_reply_without_the_asked_shape_is_bad() {
    let question = |text: Value, page: Value, level: Value| json!({"questions": [{"text": text, "page": page, "level": level}]});
    let good = || (json!("t"), json!(3), json!("easy"));
    let (text, page, level) = good();
    let mut extra_inside = question(text, page, level);
    extra_inside["questions"][0]["more"] = json!(1);
    let (text, page, level) = good();
    let mut extra_outside = question(text, page, level);
    extra_outside["more"] = json!(1);
    let wrong = [
        json!([]),
        json!({}),
        json!({"questions": "none"}),
        json!({"questions": [3]}),
        json!({"questions": [{"text": "t", "page": 3}]}),
        json!({"questions": [{"text": "t", "page": 3, "other": "easy"}]}),
        question(json!(1), json!(3), json!("easy")),
        question(json!("t"), json!("3"), json!("easy")),
        question(json!("t"), json!(3.5), json!("easy")),
        question(json!("t"), json!(3), json!("Easy")),
        question(json!("t"), json!(3), json!(null)),
        extra_inside,
        extra_outside,
    ];
    let texts = wrong.iter().map(Value::to_string);
    for text in texts.chain(["not json".to_string()]) {
        let answer = reply(Provider::Ollama, &text);
        let got = failure(Provider::Ollama, answer).await;
        assert_eq!(got, ModelError::BadReply, "{text}");
    }
}

#[tokio::test]
async fn an_empty_list_and_a_negative_number_have_the_shape() {
    let item = json!({"text": "", "page": -4, "level": "hard"});
    for json in [json!({"questions": []}), json!({"questions": [item]})] {
        let server = Server::start(reply(Provider::Ollama, &json.to_string()));
        let done = ask(settings(Provider::Ollama, &server.url)).await;
        assert_eq!(done.unwrap().json, json.to_string());
    }
}

fn refused(status: u16, retry_after: Option<String>, error: Value) -> Answer {
    Answer::Reply {
        status,
        headers: retry_after
            .map(|wait| ("retry-after", wait))
            .into_iter()
            .collect(),
        body: json!({"type": "error", "error": error}).to_string(),
    }
}

#[tokio::test]
async fn a_status_says_what_went_wrong() {
    use ModelError::{KeyRefused, NoCredit, Rejected};
    let plain = || json!({"message": "no"});
    let low = json!({
        "type": "invalid_request_error",
        "message": "Your credit balance is too low to access the API.",
    });
    let quota = json!({"code": "insufficient_quota", "type": "insufficient_quota"});
    let billing = json!({"type": "billing_error"});
    let busy = ModelError::Busy { wait: None };
    let rejected = |status| Rejected {
        status: Some(status),
    };
    for (status, error, wanted) in [
        (401, plain(), KeyRefused),
        (403, plain(), KeyRefused),
        (403, billing, NoCredit),
        (402, plain(), NoCredit),
        (400, low.clone(), NoCredit),
        (429, low, NoCredit),
        (429, quota, NoCredit),
        (429, plain(), busy),
        (503, plain(), busy),
        (529, plain(), busy),
        (400, plain(), rejected(400)),
        (404, plain(), rejected(404)),
        (500, plain(), rejected(500)),
        (502, plain(), rejected(502)),
    ] {
        for provider in [Provider::Anthropic, Provider::OpenAi] {
            let got = failure(provider, refused(status, None, error.clone())).await;
            assert_eq!(got, wanted, "{provider:?} {status} {error}");
        }
    }
}

#[tokio::test]
async fn words_about_credit_elsewhere_in_a_reply_mean_nothing() {
    let quoted = json!({"message": "no", "input": "credit balance is too low"});
    let got = failure(Provider::Anthropic, refused(400, None, quoted)).await;
    assert_eq!(got, ModelError::Rejected { status: Some(400) });
}

async fn wait_for(retry_after: &str) -> Option<Duration> {
    let answer = refused(429, Some(retry_after.to_string()), json!({}));
    match failure(Provider::Ollama, answer).await {
        ModelError::Busy { wait } => wait,
        other => panic!("{other:?}"),
    }
}

#[tokio::test]
async fn the_wait_is_read_as_seconds_and_never_passes_an_hour() {
    let seconds = |count| Some(Duration::from_secs(count));
    for (value, wanted) in [
        ("0", seconds(0)),
        ("7", seconds(7)),
        ("3600", seconds(3600)),
        ("3601", seconds(3600)),
        ("99999999999999999999999", seconds(3600)),
        ("Sun, 06 Nov 1994 08:49:37 GMT", seconds(0)),
        ("Fri, 31 Dec 9999 23:59:59 GMT", seconds(3600)),
        ("", None),
        ("-1", None),
        ("1.5", None),
        ("soon", None),
        ("Sun, 06 Nov 1994 08:49:37 CET", None),
        ("Sun, 32 Nov 2094 08:49:37 GMT", None),
        ("Sun, 06 Nob 2094 08:49:37 GMT", None),
        ("Sun, 06 Nov 2094 24:49:37 GMT", None),
    ] {
        assert_eq!(wait_for(value).await, wanted, "{value}");
    }
}

#[tokio::test]
async fn the_wait_is_read_as_a_date() {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let wait = wait_for(&http_date(now.as_secs() + 600)).await.unwrap();
    assert!((590..=600).contains(&wait.as_secs()), "{wait:?}");
}

/// The date of RFC 9110, counted year by year and month by month. The name of
/// the weekday is not read, so it is always the same here.
fn http_date(seconds: u64) -> String {
    let (mut day, time) = (seconds / 86_400, seconds % 86_400);
    let (mut year, mut month) = (1970, 0);
    let leap = |year: u64| year % 4 == 0 && year % 100 != 0 || year % 400 == 0;
    while day >= 365 + u64::from(leap(year)) {
        day -= 365 + u64::from(leap(year));
        year += 1;
    }
    let february = 28 + u64::from(leap(year));
    let lengths = [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    while day >= lengths[month] {
        day -= lengths[month];
        month += 1;
    }
    let names = "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec";
    let name = names.split(' ').nth(month).expect("a month");
    let (hour, minute, second) = (time / 3600, time / 60 % 60, time % 60);
    let day = day + 1;
    format!("Mon, {day:02} {name} {year} {hour:02}:{minute:02}:{second:02} GMT")
}

#[tokio::test]
async fn a_success_that_holds_no_reply_is_rejected() {
    for wire in PROVIDERS {
        for body in ["{}", "[]", "<html>"] {
            let answer = Answer::Reply {
                status: 200,
                headers: Vec::new(),
                body: body.to_string(),
            };
            let got = failure(wire.provider, answer).await;
            let wanted = ModelError::Rejected { status: None };
            assert_eq!(got, wanted, "{:?} {body}", wire.provider);
        }
    }
}

#[tokio::test]
async fn a_refusal_in_words_of_its_own_is_a_refusal() {
    let body = json!({
        "id": "1", "model": "m",
        "choices": [{
            "index": 0, "finish_reason": "stop",
            "message": {"role": "assistant", "content": null, "refusal": "I will not."},
        }],
    });
    let got = failure(Provider::OpenAi, Answer::json(200, &body)).await;
    assert_eq!(got, ModelError::Refused);
}
