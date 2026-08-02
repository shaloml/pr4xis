//! The language playground — the pr4xis chat pipeline, served natively, over
//! **every language the workspace can load**.
//!
//! The Hebrew plan (Phase 4, Appendix A.8) asked for a `hebrew-web` binary.
//! Phase 3 made that the wrong shape. A language stopped being a *type* and
//! became a *value* — one `impl Language for Lexicon`, with English and Hebrew
//! as two `LanguageIdentity` values carrying two `GrammarProfile`s — precisely
//! so that a third language would be a third profile and not a third code path.
//! A binary named for one language would have re-introduced, at the surface,
//! the per-language branching the core had just finished deleting.
//!
//! So this server knows no language by name. It holds a [`LANGUAGES`] table of
//! loaders, and every language-dependent rendering decision is READ from the
//! language rather than declared about it:
//!
//! * text direction comes from [`Language::writing_system`]`().direction` — the
//!   page is RTL for Hebrew because Hebrew's script IS right-to-left, not
//!   because the server was told which language is the Hebrew one;
//! * the language picker, including which language is served at `/`, is built
//!   from the table, so adding a loader adds a tab;
//! * `/api`'s translation column runs [`translate`] in BOTH directions across
//!   every OTHER loaded language, over the language-neutral CILI `ili` that
//!   Phase 0 put on `Concept` — no pair is privileged.
//!
//! Endpoints:
//!
//! * `GET /` — the playground page.
//! * `GET /languages` — the served languages: code, name, endonym-free
//!   metadata, direction, and the example chips. The page renders itself from
//!   this, so it hardcodes no language either.
//! * `GET /chat?text=…&lang=…` — a real [`pr4xis_chat::process_with_metadata`]
//!   turn. The wire envelope mirrors the WASM surface's
//!   (`response`/`duration_us`/`parsed`/`from_ontology`) so one renderer can
//!   read both.
//! * `GET /api?text=…&lang=…` — the per-token analysis: surface, POS tag, the
//!   Lambek type in `notation()` form, and the cross-language translations.
//!
//! Run: `cargo run -p pr4xis-lang-web -- 3080`.

use std::sync::Arc;
use std::thread;

use pr4xis_domains::cognitive::linguistics::english::{Lexicon, english_loaded};
use pr4xis_domains::cognitive::linguistics::hebrew::hebrew_loaded;
use pr4xis_domains::cognitive::linguistics::lambek::tokenize;
use pr4xis_domains::cognitive::linguistics::language::{Language, translate};
use pr4xis_domains::cognitive::linguistics::symbols::character::Direction;
use serde_json::{Value, json};
use tiny_http::{Header, Response, Server};

/// One servable language: how to load it, and the example inputs the page
/// offers for it.
///
/// The chips are the ONE thing here that cannot be derived. Everything else a
/// language needs to render — its name, its code, its direction — it already
/// answers for itself through [`Language`]; but "which five inputs best show
/// this language off" is an editorial choice about a demo, not a fact about a
/// grammar, so it is declared, per language, right here.
///
/// Every chip is answerable BY THE LOADED CORPUS, verified against the running
/// server, not by the hand-built test fixture. That distinction cost this file
/// its first draft: the plan's chips (`כלב`, `יונק`) come from
/// `aligned_fixture()`, and the bundled OMW Hebrew WordNet has neither — it
/// carries `כלבה` but no `כלב`, `חיה` but no `יונק`. A demo whose own examples
/// answer "I do not know the words" is worse than no demo, so the chips are
/// drawn from what the shipped data can actually reach.
struct ServedLanguage {
    load: fn() -> &'static Lexicon,
    examples: &'static [&'static str],
}

/// The served languages, in tab order. The FIRST is what `/` opens on.
///
/// Adding a language is adding a row. No other line in this file mentions a
/// specific language, and none needs to.
static LANGUAGES: &[ServedLanguage] = &[
    ServedLanguage {
        load: hebrew_loaded,
        examples: &["חתול", "מה זה חתול", "האם חתול חיה", "חתול חיה", "כלבה"],
    },
    ServedLanguage {
        load: english_loaded,
        examples: &[
            "dog",
            "a dog is a mammal",
            "is a dog a mammal",
            "what is a dog",
            "run",
        ],
    },
];

fn main() {
    let port: u16 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(3080);

    // Load every language ONCE, before binding, so the first request is not the
    // one that pays for a WN-LMF parse — and so a load failure is a startup
    // failure with a clear message, not a mysterious 500 later.
    eprintln!("pr4xis-lang-web — loading languages…");
    for served in LANGUAGES {
        let lang = (served.load)();
        eprintln!(
            "  {} ({}) — {} words, {} concepts, {}",
            lang.name(),
            lang.code(),
            count_of(lang.word_count()),
            count_of(lang.concept_count()),
            direction_attr(lang),
        );
    }
    eprintln!();
    eprintln!("  http://localhost:{port}/          — playground");
    eprintln!("  http://localhost:{port}/languages — the served languages");
    eprintln!("  http://localhost:{port}/chat?text=…&lang=…");
    eprintln!("  http://localhost:{port}/api?text=…&lang=…");
    eprintln!();

    let server = Arc::new(Server::http(format!("0.0.0.0:{port}")).expect("failed to bind"));

    let mut handles = Vec::new();
    for _ in 0..4 {
        let server = Arc::clone(&server);
        handles.push(thread::spawn(move || {
            for request in server.incoming_requests() {
                handle_request(request);
            }
        }));
    }
    for h in handles {
        let _ = h.join();
    }
}

fn handle_request(request: tiny_http::Request) {
    let url = request.url().to_string();
    let (path, query) = url.split_once('?').unwrap_or((url.as_str(), ""));
    let params = parse_query(query);

    let sent = match path {
        "/" => {
            let header = Header::from_bytes(&b"Content-Type"[..], &b"text/html; charset=utf-8"[..])
                .expect("static header is well-formed");
            request
                .respond(Response::from_string(include_str!("playground.html")).with_header(header))
        }
        "/languages" => respond_json(request, languages_envelope()),
        "/chat" => match resolve(&params) {
            Ok((lang, text)) => respond_json(request, chat_envelope(lang, &text)),
            Err(e) => respond_json(request, e),
        },
        "/api" => match resolve(&params) {
            Ok((lang, text)) => respond_json(request, api_envelope(lang, &text)),
            Err(e) => respond_json(request, e),
        },
        _ => request.respond(Response::from_string("not found").with_status_code(404)),
    };
    // A client that hung up mid-response is not this server's problem, and must
    // not take the worker thread down with it.
    let _ = sent;
}

fn respond_json(request: tiny_http::Request, body: Value) -> std::io::Result<()> {
    let header = Header::from_bytes(
        &b"Content-Type"[..],
        &b"application/json; charset=utf-8"[..],
    )
    .expect("static header is well-formed");
    request.respond(Response::from_string(body.to_string()).with_header(header))
}

/// Resolve the `lang` + `text` parameters, or return the error envelope to send
/// instead. `lang` defaults to the first served language.
fn resolve(params: &[(String, String)]) -> Result<(&'static Lexicon, String), Value> {
    let text = param(params, "text").unwrap_or_default();
    let Some(code) = param(params, "lang") else {
        return Ok(((LANGUAGES[0].load)(), text));
    };
    match LANGUAGES
        .iter()
        .map(|s| (s.load)())
        .find(|l| l.code() == code)
    {
        Some(lang) => Ok((lang, text)),
        None => Err(json!({
            "error": format!("no served language has code `{code}`"),
            "served": LANGUAGES.iter().map(|s| (s.load)().code().to_string()).collect::<Vec<_>>(),
        })),
    }
}

/// `dir` as HTML spells it — READ from the writing system, never declared.
///
/// A vertical script has no HTML `dir` value of its own (it is a `writing-mode`
/// concern), so it renders left-to-right and says so honestly rather than
/// silently claiming to be handled.
fn direction_attr(lang: &dyn Language) -> &'static str {
    match lang.writing_system().direction {
        Direction::RightToLeft => "rtl",
        Direction::LeftToRight | Direction::TopToBottom => "ltr",
    }
}

/// A [`Quantity`](pr4xis_domains::formal::math::quantity::value::Quantity)
/// carrying a COUNT, as an integer.
///
/// `word_count` / `concept_count` are typed as physical quantities — a value
/// plus a [`Dimension`](pr4xis_domains::formal::math::quantity::dimension::Dimension) —
/// because the trait that returns them refuses to hand back a bare number. A
/// count is dimensionless and integral, so the surface projects the value and
/// drops the (empty) dimension rather than printing `4212 ` with a trailing
/// space where a unit would go.
fn count_of(q: pr4xis_domains::formal::math::quantity::value::Quantity) -> u64 {
    q.value as u64
}

fn languages_envelope() -> Value {
    let served: Vec<Value> = LANGUAGES
        .iter()
        .map(|s| {
            let lang = (s.load)();
            json!({
                "code": lang.code(),
                "name": lang.name(),
                "dir": direction_attr(lang),
                "script": lang.writing_system().name,
                "words": count_of(lang.word_count()),
                "concepts": count_of(lang.concept_count()),
                "examples": s.examples,
            })
        })
        .collect();
    json!({ "languages": served })
}

/// A real chat turn. Field names mirror the WASM crate's `build_chat_presentation`
/// envelope so a renderer written against one surface reads the other unchanged.
fn chat_envelope(lang: &'static Lexicon, text: &str) -> Value {
    let result = pr4xis_chat::process_with_metadata(lang, text);
    json!({
        "input": text,
        "lang": lang.code(),
        "dir": direction_attr(lang),
        "response": result.response,
        "duration_us": result.duration_us,
        "token_count": result.token_count,
        "parsed": result.parsed,
        "from_ontology": result.from_ontology,
        "user_act": format!("{:?}", result.user_act),
        "speech_act": format!("{:?}", result.system_act),
        "why": result.why,
    })
}

/// The per-token analysis, plus translation into every OTHER served language.
fn api_envelope(lang: &'static Lexicon, text: &str) -> Value {
    let tokens: Vec<Value> = tokenize::tokenize(text, lang)
        .iter()
        .map(|t| {
            json!({
                "word": t.word,
                "pos": lang.lexical_lookup(&t.word).map(|e| format!("{:?}", e.pos_tag())),
                "lambek": t.lambek_type.notation(),
                "translations": translations_of(lang, &t.word),
            })
        })
        .collect();
    json!({
        "input": text,
        "lang": lang.code(),
        "dir": direction_attr(lang),
        "tokens": tokens,
    })
}

/// `word` rendered in every served language OTHER than its own, over the
/// language-neutral CILI `ili`.
///
/// Both directions fall out of one loop: [`translate`] is symmetric in its
/// arguments, so "Hebrew → English" and "English → Hebrew" are the same call
/// with the table entries swapped — which is why neither direction is written
/// down here.
fn translations_of(from: &'static Lexicon, word: &str) -> Value {
    let mut out = serde_json::Map::new();
    for served in LANGUAGES {
        let to = (served.load)();
        if to.code() == from.code() {
            continue;
        }
        let words = translate(word, from, to);
        if !words.is_empty() {
            out.insert(to.code().to_string(), json!(words));
        }
    }
    Value::Object(out)
}

fn param(params: &[(String, String)], key: &str) -> Option<String> {
    params
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.clone())
        .filter(|v| !v.is_empty())
}

fn parse_query(query: &str) -> Vec<(String, String)> {
    query
        .split('&')
        .filter(|p| !p.is_empty())
        .map(|pair| {
            let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
            (percent_decode(k), percent_decode(v))
        })
        .collect()
}

/// Percent-decode one query component.
///
/// Decodes to BYTES first and only then to UTF-8: a Hebrew query arrives as
/// three-byte sequences percent-encoded one byte at a time (`כ` is `%D7%9B`),
/// so decoding per-escape into `char` would corrupt every non-ASCII surface the
/// playground exists to show. Invalid UTF-8 is replaced rather than rejected —
/// a mangled query should render as mojibake, not 500.
fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => match hex_pair(bytes[i + 1], bytes[i + 2]) {
                Some(byte) => {
                    out.push(byte);
                    i += 3;
                }
                None => {
                    out.push(bytes[i]);
                    i += 1;
                }
            },
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_pair(hi: u8, lo: u8) -> Option<u8> {
    let digit = |c: u8| (c as char).to_digit(16).map(|d| d as u8);
    Some(digit(hi)? << 4 | digit(lo)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_decode_reassembles_multibyte_utf8() {
        // `כלב` — nine bytes, nine escapes. Decoding per-escape into `char`
        // would yield three mojibake chars instead of three Hebrew letters.
        assert_eq!(percent_decode("%D7%9B%D7%9C%D7%91"), "כלב");
    }

    #[test]
    fn percent_decode_handles_plus_and_literals() {
        assert_eq!(percent_decode("a+dog+is+a+mammal"), "a dog is a mammal");
        assert_eq!(percent_decode("100%"), "100%");
        assert_eq!(percent_decode("%zz"), "%zz");
    }

    #[test]
    fn query_parses_both_params_in_either_order() {
        let p = parse_query("lang=he&text=%D7%9B%D7%9C%D7%91");
        assert_eq!(param(&p, "lang").as_deref(), Some("he"));
        assert_eq!(param(&p, "text").as_deref(), Some("כלב"));
        let p = parse_query("text=dog&lang=en");
        assert_eq!(param(&p, "lang").as_deref(), Some("en"));
        assert_eq!(param(&p, "text").as_deref(), Some("dog"));
    }

    #[test]
    fn direction_is_read_from_the_writing_system() {
        // The assertion the whole design rests on: nothing in this binary knows
        // WHICH language is the right-to-left one — the script says so.
        assert_eq!(direction_attr(hebrew_loaded()), "rtl");
        assert_eq!(direction_attr(english_loaded()), "ltr");
    }

    #[test]
    fn unknown_language_code_is_a_named_error_not_a_default() {
        let params = parse_query("lang=xx&text=dog");
        let err = resolve(&params).expect_err("`xx` is not served");
        assert!(err["error"].as_str().unwrap().contains("xx"));
        assert!(err["served"].as_array().unwrap().contains(&json!("he")));
    }

    #[test]
    fn missing_lang_serves_the_first_table_entry() {
        let params = parse_query("text=dog");
        let (lang, text) = resolve(&params).expect("no `lang` is legal");
        assert_eq!(lang.code(), (LANGUAGES[0].load)().code());
        assert_eq!(text, "dog");
    }
}
