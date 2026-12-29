# phonon-native-en

A speech server: the English voices of [Phonon](https://huggingface.co/gradium/phonon-31m-en) on a Linux x86-64 CPU. It gets a sentence and a voice, and gives the audio. It is free, and needs no GPU and no account.

It is an example of a speech server for [aula](https://github.com/lucasavila00/aula), a program that makes narrated videos. aula speaks its own voices, and gets each other voice from a server with this small HTTP API. Other programs can use the server too.

**The server has no authentication: run it in a private network.** Each program that can reach it can use it. The command below lets only the programs of the same computer reach it. For a program in another container, put both in one Docker network and leave out `--publish`.

## Run it

```bash
docker run --detach --name phonon-native-en --restart unless-stopped \
  --publish 127.0.0.1:8080:8080 --volume phonon-voices:/voices \
  ghcr.io/lucasavila00/phonon-native-en
```

The volume `/voices` has the files of the model and of the voices, 71 MB in total. When it starts, the server downloads the files that the volume does not have, and checks the SHA-256 of each file. Then it loads the model one time. It is ready when `docker logs phonon-native-en` shows `listening on http://0.0.0.0:8080`.

For an install that does not change, use the tag of one commit: `ghcr.io/lucasavila00/phonon-native-en:<commit>`, with the full SHA of a commit of `main`.

The server runs as the user 1000. A Docker volume has the correct owner. If you use a folder of the computer in its place, give the folder to the user 1000.

### Another address or folder

The image has the arguments `0.0.0.0:8080 /voices`. To change them, put both after the name of the image.

| Argument | Meaning |
| --- | --- |
| `<address>` | The IP address and the port. With the port 0, the system selects one. |
| `<folder>` | The folder of the files. A file is at `<sha256>/<name>`. |

## The API

Two calls: the list of the voices, and the speech of one sentence.

```bash
curl http://localhost:8080/voices

curl http://localhost:8080/speech -o speech.wav \
  --json '{ "voice": "phonon/hugh", "text": "The derivative is the slope of the curve." }'
```

`GET /health` answers `200` and `ok`: the voices are loaded.

### `GET /voices`

The answer is JSON:

```ts
interface Voices { voices: Voice[] }
interface Voice {
  id: string;          // "phonon/hugh"
  name: string;        // "Hugh"
  gender: "female" | "male";
  locale: string;      // "en-GB" or "en-US"
  description: string; // one line
  dollarsPerMinute: 0; // the price of one minute of sound, in US dollars: the server is free
  version: string;     // another text = the same sentence has another sound
}
```

A program can keep the audio of a sentence. It must ask for the sentence again only when the `version` of the voice changes.

### `POST /speech`

The body is JSON, with the content type `application/json`:

| Field | Meaning |
| --- | --- |
| `voice` | The `id` of a voice of the list. |
| `text` | One sentence, of 2,000 bytes or less in UTF-8. |

| Answer | Meaning |
| --- | --- |
| `200`, `audio/wav` | The sound: a WAV file with 16-bit PCM, one channel, 24 kHz. The header `Speech-Cost-Dollars` has the cost of the sentence in US dollars: `0`. |
| `400` and a text | The JSON is not correct, or the server does not have the voice. |
| `415` and a text | The content type is not JSON. So a web page of another site cannot use a server on your computer. |
| `422` and a text | The model cannot speak this sentence: it is empty or too long, for example. |
| `500` and a text | A defect of the server. |

The settings of the model and its seed are fixed, so a sentence gives the same audio each time.

## The CPU

- One sentence uses one thread. The server speaks one sentence for each thread of the CPU at the same time, or fewer when the container has a CPU limit. The other requests wait, first in, first out.
- The CPU must have AVX2 (the level x86-64-v3). If not, the server stops with a message. The q8 kernels of the runtime are for AVX2 only: the server does not use AVX-512 or VNNI.

## Licenses

The server has the [MIT license](LICENSE). Its runtime ([`ptts`](https://crates.io/crates/ptts) and [`xn`](https://crates.io/crates/xn)) has the MIT or Apache-2.0 license. The model ([`phonon-31m-en`](https://huggingface.co/gradium/phonon-31m-en)) has the Apache-2.0 license.

## For contributors

Install Rust with [rustup](https://rustup.rs), and the C compiler of musl (`musl-tools` on Debian and Ubuntu).

```bash
cargo test                                # the server, with the real model
cargo build --release
docker build --tag phonon-native-en .     # the image, from the release build
tests/image.sh                            # the image lists its voices and speaks
```

The tests keep the files of the voices in the folder `voices/`. `.cargo/config.toml` has the target and the flags of the compiler: the runtime selects its kernels when it is compiled, and a build without the flags does not start.

CI runs these steps on each pull request. A push to `main` also publishes the image, with the tags `latest` and the SHA of the commit.
