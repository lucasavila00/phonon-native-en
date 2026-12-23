//! The files of the English model of Phonon (Phonon 31M, Apache-2.0) and of its voices.

/// The folder of the files on their host.
pub const HOST: &str = "https://aula.lucasavila.com/aula-cdn/aula-models/phonon/";

/// A file of the host.
pub struct File {
    pub name: &'static str,
    pub sha256: &'static str,
}

const fn file(name: &'static str, sha256: &'static str) -> File {
    File { name, sha256 }
}

/// The weights of the model.
pub const WEIGHTS: File = file(
    "model.q8-a7d9aad2.gguf",
    "a7d9aad2cd6dc66473f24a08bc6d2939030ef4d751ef82349361fbef3272dbae",
);

/// The tokenizer of the model.
pub const TOKENIZER: File = file(
    "tokenizer-691a0006.json",
    "691a00068fa7b989f2f3e5ae5daa2d1a5bb319f2d5360deafcfb19a8bb6e7936",
);

/// The configuration of the model.
pub const CONFIG: File = file(
    "config-b5d0f883.json",
    "b5d0f88353638370d94035b7d73d7d6577c0554d78f8d7ecfd40490aae39ae85",
);

/// Each voice: its id and its file.
pub const VOICES: [(&str, File); 25] = [
    (
        "phonon/zoey",
        file(
            "NbpkqMVS3CJeq2j8-97c7f8c2.safetensors",
            "97c7f8c253413574406ab80dd23f49c3ebb2517163b00a9bf86b9c4cf43e7e23",
        ),
    ),
    (
        "phonon/juniper",
        file(
            "NIWIOv5vTi5eRMj8-444378eb.safetensors",
            "444378eb06b7c492b86e8fc7d13e4db1a3c0cf3e68891a960bf6f0a41a13ef35",
        ),
    ),
    (
        "phonon/everly",
        file(
            "vjFyp2BcCyTlUmYb-958ea94d.safetensors",
            "958ea94da14f46dd48c7f64adac11ed2ad2aa45f7ccd165dfebab5272664402e",
        ),
    ),
    (
        "phonon/harper",
        file(
            "4SZHfMpw-p46Ywgs-6b3da6e2.safetensors",
            "6b3da6e2d796a20c51af892c482bd6509fb88267a221aff83c870843dee2a123",
        ),
    ),
    (
        "phonon/hadley",
        file(
            "bXwrkHhURL1VFJdG-a879938a.safetensors",
            "a879938aa9a2df0a8220bdadef88137929f71e887bd91e7db205bd5fa11661d2",
        ),
    ),
    (
        "phonon/delia",
        file(
            "nGzMHMPAWGaJFHOo-a0c3dcb9.safetensors",
            "a0c3dcb91b2247eca56536be9ae8e8becc1c807b1136c5fe101552d6a155b24a",
        ),
    ),
    (
        "phonon/easton",
        file(
            "LMDIYE0Oa377Qh6Z-45c58267.safetensors",
            "45c582673cb20edb04ddcca2b5a8865ddfb0a82599efadb269021e87d20fbdd4",
        ),
    ),
    (
        "phonon/micah",
        file(
            "40QrMVgAxFiUnP9f-0de1098d.safetensors",
            "0de1098d1051686a138d068e83ff09deb5053328bc74ec9541a1fdb90bfc24da",
        ),
    ),
    (
        "phonon/trevor",
        file(
            "0zLApsZfVLLNaEGl-dc1341c8.safetensors",
            "dc1341c8937af5534e6bbcc5c0fc5e7c10312229b59061228074f93683fe2261",
        ),
    ),
    (
        "phonon/russell",
        file(
            "_6Aslh2DxfmnRLmP-beae9e40.safetensors",
            "beae9e4030efce0a935fcb0f807dc0784d598bcaa87ad4aacb047436b1eaa411",
        ),
    ),
    (
        "phonon/preston",
        file(
            "qIxlZ7Ei8KvWlyQH-6e04b84d.safetensors",
            "6e04b84d3ae8751b22bca0a4f63936f9cb648f4f2182b2d0788071ea1c0b68a1",
        ),
    ),
    (
        "phonon/miles",
        file(
            "d9XCyhjo4JhkHF1d-eab20e4f.safetensors",
            "eab20e4f159b48cfbc01b1885804e24f681f80e7a64f909182763a4e3361bee8",
        ),
    ),
    (
        "phonon/maeve",
        file(
            "6PWnV0Nq4wu7RVBT-56494ee6.safetensors",
            "56494ee67d533ad227ff0dfd0b1c13ff5aa91f1ad6e596e66c2986ba3005e844",
        ),
    ),
    (
        "phonon/freya",
        file(
            "GgfEkEJtxZR7gnpy-eb3cd474.safetensors",
            "eb3cd47418349e618408c16bea7153988b3ad04b41a6033039dd474a9a4dcd23",
        ),
    ),
    (
        "phonon/pippa",
        file(
            "uem82D50GRv2Dwma-d41a8f01.safetensors",
            "d41a8f01d6e33450f1ce062d332914da10beee99e585dab531750706f187c48a",
        ),
    ),
    (
        "phonon/elodie-rose",
        file(
            "y9bQqIDnyxwqK01t-21eade9d.safetensors",
            "21eade9d83b2e66b9364e1b6cd999a3a6704c000a71f27f34e05ace5cdfd58bb",
        ),
    ),
    (
        "phonon/imogen",
        file(
            "gDT1nz7Ie36ZhL-C-1980ab3c.safetensors",
            "1980ab3c35fa98a25b5f3b5e643fd852e14ca8a12a4a26b06aaf1abf2a8c68b1",
        ),
    ),
    (
        "phonon/lottie",
        file(
            "m9MxpY6IUGXtWp76-a906ebf1.safetensors",
            "a906ebf17e43fded12b3d6bd077abb2df33bc86eff51c1beeb82e5d416527db3",
        ),
    ),
    (
        "phonon/alfie",
        file(
            "X6NceqF285Gr04gb-4de75497.safetensors",
            "4de75497fff3030168e8aa6dca23ffeb332b1bc8c25d0bf3507ceadac953ae9c",
        ),
    ),
    (
        "phonon/hugh",
        file(
            "YyKcxPG7iIgS3jsK-3169d74b.safetensors",
            "3169d74b47a54d1eb15e4c243f56393abe9fe90c7e1c308ecf96ee67618b152a",
        ),
    ),
    (
        "phonon/edwin",
        file(
            "zUCxzrOrugTSis03-ff1d0735.safetensors",
            "ff1d0735b8b45710462b1d1f846da040f970c6eb62c7c2f36dbfb8e5bde74f1e",
        ),
    ),
    (
        "phonon/spencer",
        file(
            "JOW0vchyswkQUMDS-cc9ac110.safetensors",
            "cc9ac1107b0ffce282374a19beb7bfa95847724e6b7afbac991b4ae4277d5e6d",
        ),
    ),
    (
        "phonon/toby",
        file(
            "dME3IWyZBvmh1n1q-09ab315c.safetensors",
            "09ab315c7f4b72b4d71e66cb756184cedfb1f14d222d096e115bf95bfe7b29dc",
        ),
    ),
    (
        "phonon/teddy",
        file(
            "Zn7g6NxLqXlJb7Qi-baea0ea9.safetensors",
            "baea0ea9506f3237a5ebfc61afb7c72dbd189c5603b199ef42fbb00dbda379e0",
        ),
    ),
    (
        "phonon/bryony",
        file(
            "gfP44RlHwr2kEwk7-bcc207a7.safetensors",
            "bcc207a73b7885e45b49ab633d3377a10158292e3a7cef9cd6764ad107f1cb9b",
        ),
    ),
];
