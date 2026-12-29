//! Requests to the server, with the real model. The files are in the folder `voices/` of the repository. The server
//! downloads those that are not there.

use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};

use reqwest::{Client, StatusCode, header};
use serde_json::{Value, json};

/// The bytes of the header of a WAV file, before its samples.
const HEADER: usize = 44;

struct Server {
    process: Child,
    address: String,
    http: Client,
}

impl Server {
    fn start() -> Self {
        let mut process = Command::new(env!("CARGO_BIN_EXE_phonon-native-en"))
            .arg("127.0.0.1:0")
            .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/voices"))
            .stdout(Stdio::piped())
            .spawn()
            .expect("the server starts");
        let lines = BufReader::new(process.stdout.take().expect("its output")).lines();
        let address = lines
            .map(|line| line.expect("a line"))
            .find_map(|line| line.strip_prefix("listening on ").map(str::to_owned))
            .expect("the server listens");
        // The address is HTTP: no certificates.
        let http = Client::builder().tls_backend_preconfigured(no_tls()).build().expect("a client");
        Self { process, address, http }
    }

    async fn wav(&self, voice: &str, text: &str) -> Vec<u8> {
        let url = format!("{}/speech", self.address);
        let asked = json!({ "voice": voice, "text": text });
        let answer = self.http.post(url).json(&asked).send().await.expect("an answer");
        assert_eq!(answer.status(), StatusCode::OK, "{:?}", answer.text().await);
        assert_eq!(answer.headers()[header::CONTENT_TYPE], "audio/wav");
        assert_eq!(answer.headers()["speech-cost-dollars"], "0");
        answer.bytes().await.expect("a body").to_vec()
    }

    /// The status and the text of a request that gets no speech.
    async fn refused(&self, content_type: &str, body: String) -> (StatusCode, String) {
        let request = self.http.post(format!("{}/speech", self.address));
        let request = request.header(header::CONTENT_TYPE, content_type).body(body);
        let answer = request.send().await.expect("an answer");
        (answer.status(), answer.text().await.expect("text"))
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.process.kill().expect("the server stops");
        self.process.wait().expect("the server ended");
    }
}

fn no_tls() -> rustls::ClientConfig {
    let provider = rustls::crypto::aws_lc_rs::default_provider();
    rustls::ClientConfig::builder_with_provider(provider.into())
        .with_safe_default_protocol_versions()
        .expect("the versions of TLS")
        .with_root_certificates(rustls::RootCertStore::empty())
        .with_no_client_auth()
}

/// Checks that `wav` is 24 kHz, mono, 16-bit PCM, and has the sound of a sentence of some words.
fn is_speech(wav: &[u8]) {
    assert_eq!(&wav[..4], b"RIFF");
    assert_eq!(wav[20..24], [1, 0, 1, 0], "PCM, mono");
    assert_eq!(wav[24..28], 24_000_u32.to_le_bytes());
    assert_eq!(wav[34..36], [16, 0]);
    let (samples, _) = wav[HEADER..].as_chunks::<2>();
    let samples = samples.iter().map(|bytes| f64::from(i16::from_le_bytes(*bytes)) / 32768.0);
    let count = samples.len() as f64;
    let seconds = count / 24_000.0;
    assert!((1.5..6.0).contains(&seconds), "{seconds} s");
    let loudness = 10.0 * (samples.map(|x| x * x).sum::<f64>() / count).log10();
    assert!((-35.0..-10.0).contains(&loudness), "{loudness} dBFS");
}

/// One test, because each server loads the model and all the voices.
#[tokio::test]
async fn the_server_speaks_its_voices() {
    let server = Server::start();
    let health =
        server.http.get(format!("{}/health", server.address)).send().await.expect("an answer");
    assert_eq!(health.status(), StatusCode::OK);

    let voices = server.http.get(format!("{}/voices", server.address)).send().await;
    let voices: Value = voices.expect("an answer").json().await.expect("JSON");
    let voices = voices["voices"].as_array().expect("a list");
    assert_eq!(voices.len(), 25);
    assert_eq!(
        voices.iter().find(|voice| voice["id"] == "phonon/hugh"),
        Some(&json!({
            "id": "phonon/hugh",
            "name": "Hugh",
            "gender": "male",
            "locale": "en-GB",
            "description": "Soft and close, airy in texture, with lively pitch movement and an attentive, sincere delivery.",
            "dollarsPerMinute": 0,
            "version": "1",
        }))
    );

    // Three sentences at the same time.
    let sentence = "The derivative is the slope of the curve at one point.";
    let (first, bank, light) = tokio::join!(
        server.wav("phonon/hugh", sentence),
        server.wav("phonon/hugh", "A bank keeps a part of each deposit as a reserve."),
        server.wav("phonon/hugh", "The light of the sun takes eight minutes to reach us."),
    );
    for wav in [&first, &bank, &light] {
        is_speech(wav);
    }

    // The same sentence gives the same audio, also two times at the same time.
    let (second, third) =
        tokio::join!(server.wav("phonon/hugh", sentence), server.wav("phonon/hugh", sentence));
    assert!(first == second && first == third);

    let json = "application/json";
    let asked = |voice: &str, text: &str| json!({ "voice": voice, "text": text }).to_string();
    let (status, why) = server.refused("text/plain", asked("phonon/hugh", sentence)).await;
    assert_eq!(status, StatusCode::UNSUPPORTED_MEDIA_TYPE);
    assert!(why.contains("application/json"), "{why}");
    // JSON that is not complete, and JSON with no text.
    for (body, part) in [("{", "EOF"), (r#"{ "voice": "phonon/hugh" }"#, "missing field `text`")] {
        let (status, why) = server.refused(json, body.to_owned()).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(why.contains(part), "{why}");
    }
    assert_eq!(
        server.refused(json, asked("phonon/nobody", sentence)).await,
        (
            StatusCode::BAD_REQUEST,
            "no voice \"phonon/nobody\": GET /voices has the list".to_owned()
        )
    );
    // Sentences that the model cannot speak.
    for (text, why) in [
        (" ", "nothing to synthesize: the text is empty"),
        (&"word ".repeat(500), "the sentence has 2500 bytes, and the limit is 2000"),
    ] {
        assert_eq!(
            server.refused(json, asked("phonon/hugh", text)).await,
            (StatusCode::UNPROCESSABLE_ENTITY, why.to_owned())
        );
    }
}
