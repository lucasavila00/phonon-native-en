# phonon-native-en

A speech server: the English voices of [Phonon](https://huggingface.co/gradium/phonon-31m-en) on a Linux x86-64 CPU. It gets a sentence and a voice, and gives the audio. It needs no GPU and no speech API.

**The server has no authentication: run it in a private network.**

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

## The requests

```bash
curl 'http://localhost:8080/speech?voice=phonon/hugh' \
  --data-raw 'The derivative is the slope of the curve.' -o speech.wav
```

| Request | Answer |
| --- | --- |
| `POST /speech?voice=<id>` | `200` and `audio/wav`: 24 kHz, mono, 16-bit PCM. |
| `GET /health` | `200` and `ok`: the voices are loaded. |

| Input | Meaning |
| --- | --- |
| `<id>` | A voice of [`src/voices.rs`](src/voices.rs), for example `phonon/hugh`. |
| The body | One sentence, as UTF-8 text of 2,000 bytes or less. |

Incorrect input gets a `4xx` status and a message of one line. The settings of the model and its seed are fixed, so a sentence gives the same audio each time.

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
tests/image.sh                            # the image speaks one sentence
```

The tests keep the files of the voices in the folder `voices/`. `.cargo/config.toml` has the target and the flags of the compiler: the runtime selects its kernels when it is compiled, and a build without the flags does not start.

CI runs these steps on each pull request. A push to `main` also publishes the image, with the tags `latest` and the SHA of the commit.
