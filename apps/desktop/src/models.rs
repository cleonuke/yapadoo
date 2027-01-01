//! Downloads the models the chosen languages need, and nothing else.

use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;
use std::time::Duration;

use flate2::write::GzDecoder;
use sha2::{Digest, Sha256};
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
use yapadoo_core::languages::{Download, MODEL_BASE_URL, downloads};

/// The files for `codes` that are not in `folder` yet.
pub fn missing(folder: &Path, codes: &[&str]) -> Vec<Download> {
    downloads(codes)
        .into_iter()
        .filter(|download| !folder.join(&download.file).exists())
        .collect()
}

/// Fetch what is missing. `progress` gets the bytes done so far and the total.
/// A file only appears under its real name once it is complete and its checksum matches.
pub fn fetch(folder: &Path, codes: &[&str], mut progress: impl FnMut(u64, u64)) -> Result<(), String> {
    let wanted = missing(folder, codes);
    let total = wanted.iter().map(|d| d.gz_bytes).sum();
    fs::create_dir_all(folder).map_err(disk)?;
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(20)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .tls_config(
            TlsConfig::builder()
                .provider(TlsProvider::NativeTls)
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
        .build()
        .into();
    let mut done = 0;
    progress(done, total);
    for download in &wanted {
        let response = agent
            .get(format!("{MODEL_BASE_URL}/{}.gz", download.file))
            .call()
            .map_err(|e| format!("The download didn't start. Check your internet connection and try again. ({e})"))?;
        unpack(response.into_body().into_reader(), download, folder, |bytes| {
            done += bytes;
            progress(done, total);
        })?;
    }
    Ok(())
}

fn unpack(mut from: impl Read, download: &Download, folder: &Path, mut received: impl FnMut(u64)) -> Result<(), String> {
    let partial = folder.join(format!("{}.part", download.file));
    let mut unzip = GzDecoder::new(File::create(&partial).map_err(disk)?);
    let mut hash = Sha256::new();
    let mut buffer = vec![0; 128 * 1024];
    loop {
        let n = from
            .read(&mut buffer)
            .map_err(|e| format!("The download was interrupted. Check your internet connection and try again. ({e})"))?;
        if n == 0 {
            break;
        }
        hash.update(&buffer[..n]);
        unzip.write_all(&buffer[..n]).map_err(disk)?;
        received(n as u64);
    }
    let actual: String = hash.finalize().iter().map(|byte| format!("{byte:02x}")).collect();
    if actual != download.gz_sha256 {
        let _ = fs::remove_file(partial);
        return Err("The download arrived damaged. Try again.".into());
    }
    unzip.finish().and_then(|file| file.sync_all()).map_err(disk)?;
    fs::rename(partial, folder.join(&download.file)).map_err(disk)
}

/// Delete the models that `codes` don't need.
pub fn remove_unused(folder: &Path, codes: &[&str]) {
    let needed = downloads(codes);
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        if !needed.iter().any(|d| entry.file_name() == d.file.as_str()) {
            let _ = fs::remove_file(entry.path());
        }
    }
}

fn disk(error: std::io::Error) -> String {
    format!("The language couldn't be saved. Check that there is free disk space. ({error})")
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::{Compression, write::GzEncoder};

    fn folder(name: &str) -> std::path::PathBuf {
        let folder = std::env::temp_dir().join(format!("yapadoo-{name}-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn only_a_file_with_the_right_checksum_is_kept() {
        let folder = folder("unpack");
        let mut zip = GzEncoder::new(Vec::new(), Compression::fast());
        zip.write_all(b"model").unwrap();
        let zipped = zip.finish().unwrap();
        let sum: String = Sha256::digest(&zipped).iter().map(|b| format!("{b:02x}")).collect();
        let mut download = Download {
            file: "a.tzf".into(),
            gz_sha256: "wrong",
            gz_bytes: zipped.len() as u64,
        };
        assert!(unpack(&zipped[..], &download, &folder, |_| {}).is_err());
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 0);

        download.gz_sha256 = sum.leak();
        unpack(&zipped[..], &download, &folder, |_| {}).unwrap();
        assert_eq!(fs::read(folder.join("a.tzf")).unwrap(), b"model");
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 1);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn removing_a_language_keeps_files_others_share() {
        let folder = folder("unused");
        for file in ["silero_vad.onnx", "tinylid.bin", "en-ru-uk.tzf", "bn.tzf", "ja.tzf.part"] {
            fs::write(folder.join(file), "").unwrap();
        }
        assert!(missing(&folder, &["en", "bn"]).is_empty());
        remove_unused(&folder, &["ru"]);
        assert!(missing(&folder, &["en"]).is_empty(), "English and Russian share a file");
        assert_eq!(missing(&folder, &["bn"]).len(), 1);
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 3);
        fs::remove_dir_all(folder).unwrap();
    }
}
