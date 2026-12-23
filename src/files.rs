//! The folder of the files of the model and of the voices.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use std::{fs, io};

use reqwest::Client;
use rustls::crypto::aws_lc_rs;
use rustls::{ClientConfig, RootCertStore};
use sha2::{Digest, Sha256};

use crate::Failure;
use crate::voices::{File, HOST};

/// The folder of the files: a file is at `<sha256>/<name>`.
pub struct Folder {
    path: PathBuf,
    http: Client,
}

impl Folder {
    pub fn new(path: PathBuf) -> Result<Self, Failure> {
        let roots = RootCertStore { roots: webpki_roots::TLS_SERVER_ROOTS.to_vec() };
        let tls = ClientConfig::builder_with_provider(Arc::new(aws_lc_rs::default_provider()))
            .with_safe_default_protocol_versions()?
            .with_root_certificates(roots)
            .with_no_client_auth();
        let http = Client::builder()
            .tls_backend_preconfigured(tls)
            .connect_timeout(Duration::from_secs(10))
            .read_timeout(Duration::from_secs(60))
            .build()?;
        Ok(Self { path, http })
    }

    /// The path of `file`. Downloads the file when the folder does not have it.
    pub async fn file(&self, file: &File) -> Result<PathBuf, Failure> {
        let path = self.path.join(file.sha256).join(file.name);
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                self.download(file, &path).await?;
                return Ok(path);
            }
            Err(error) => return Err(format!("{}: {error}", path.display()).into()),
        };
        if !is(&bytes, file) {
            let path = path.display();
            return Err(format!("{path} does not have its SHA-256: delete the file").into());
        }
        Ok(path)
    }

    async fn download(&self, file: &File, path: &Path) -> Result<(), Failure> {
        let url = format!("{HOST}{}", file.name);
        println!("download {url}");
        let answer = self.http.get(&url).send().await?.error_for_status()?;
        let bytes = answer.bytes().await?;
        if !is(&bytes, file) {
            return Err(format!("{url} does not have its SHA-256").into());
        }
        // The file gets its name when it is complete.
        let part = path.with_extension(format!("{}.part", std::process::id()));
        fs::create_dir_all(path.parent().unwrap_or(&self.path))?;
        fs::write(&part, bytes)?;
        fs::rename(&part, path)?;
        Ok(())
    }
}

/// True when `bytes` are the content of `file`.
fn is(bytes: &[u8], file: &File) -> bool {
    format!("{:x}", Sha256::digest(bytes)) == file.sha256
}
