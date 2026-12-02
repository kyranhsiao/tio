use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    error::Error,
    fs::{self, File},
    future::Future,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::OnceLock,
    time::Duration,
};
use tauri::{AppHandle, Emitter, Manager};
use tempfile::NamedTempFile;

#[cfg(debug_assertions)]
const LOCAL_BASE_URL: &str = "http://127.0.0.1:4174";
const PROGRESS_EVENT: &str = "tool-install-progress";
const MAX_HTTPS_REDIRECTS: usize = 5;

type ToolError = Box<dyn Error + Send + Sync>;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ToolManifest {
    #[serde(default)]
    base_urls: Vec<String>,
    packages: Vec<ToolPackage>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ToolPackage {
    id: String,
    version: String,
    asset: String,
    kind: String,
    sha256: String,
    max_bytes: usize,
    #[serde(default)]
    url: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ToolInstallProgress {
    pub tool_id: String,
    pub downloaded: u64,
    pub total: Option<u64>,
}

static MANIFEST: OnceLock<ToolManifest> = OnceLock::new();

fn manifest() -> &'static ToolManifest {
    MANIFEST.get_or_init(|| {
        serde_json::from_str(include_str!("../../tool-packages/manifest.json"))
            .expect("valid tool-packages/manifest.json")
    })
}

fn lookup_package(tool_id: &str) -> Result<&'static ToolPackage, ToolError> {
    manifest()
        .packages
        .iter()
        .find(|pkg| pkg.id == tool_id)
        .ok_or_else(|| format!("Unknown tool package: {tool_id}").into())
}

fn tools_root(app: &AppHandle) -> Result<PathBuf, ToolError> {
    Ok(app.path().app_local_data_dir()?.join("tools"))
}

fn tool_dir(root: &Path, package: &ToolPackage) -> PathBuf {
    root.join(&package.id)
}

fn tool_path(root: &Path, package: &ToolPackage) -> PathBuf {
    tool_dir(root, package).join(&package.asset)
}

fn verified(bytes: &[u8], package: &ToolPackage) -> bool {
    if bytes.len() > package.max_bytes {
        return false;
    }
    if package.kind == "wasm" && !bytes.starts_with(b"\0asm\x01\0\0\0") {
        return false;
    }
    let digest = format!("{:x}", Sha256::digest(bytes));
    digest == package.sha256
}

/// Load a verified package from disk.
fn load_at(root: &Path, package: &ToolPackage) -> Result<Option<Vec<u8>>, ToolError> {
    let path = tool_path(root, package);
    let file = match File::open(&path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    let mut bytes = Vec::new();
    Read::take(file, package.max_bytes as u64 + 1).read_to_end(&mut bytes)?;
    Ok(verified(&bytes, package).then_some(bytes))
}

/// List IDs of all manifest packages currently installed and valid on disk.
fn list_installed_at(root: &Path) -> Result<Vec<String>, ToolError> {
    let mut installed = Vec::new();
    for package in &manifest().packages {
        if load_at(root, package)?.is_some() {
            installed.push(package.id.clone());
        }
    }
    Ok(installed)
}

/// Download a manifest package and publish it atomically only after verification.
async fn install_at(
    root: &Path,
    package: &ToolPackage,
    download: impl Future<Output = Result<Vec<u8>, ToolError>>,
) -> Result<Vec<u8>, ToolError> {
    if let Some(bytes) = load_at(root, package)? {
        return Ok(bytes);
    }

    let bytes = download.await?;
    if !verified(&bytes, package) {
        return Err("Tool package failed integrity verification".into());
    }

    let directory = tool_dir(root, package);
    fs::create_dir_all(&directory)?;
    let path = tool_path(root, package);
    let mut pending = NamedTempFile::new_in(&directory)?;
    pending.write_all(&bytes)?;
    pending.persist(&path)?;
    Ok(bytes)
}

/// Remove the isolated tool directory; missing directories are treated as success.
fn uninstall_at(root: &Path, package: &ToolPackage) -> Result<(), ToolError> {
    let directory = tool_dir(root, package);
    match fs::remove_dir_all(&directory) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}

fn https_redirect_policy() -> reqwest::redirect::Policy {
    reqwest::redirect::Policy::custom(|attempt| {
        if attempt.previous().len() >= MAX_HTTPS_REDIRECTS {
            attempt.error("Too many redirects")
        } else if attempt.url().scheme() != "https" {
            attempt.error("Redirect target must use HTTPS")
        } else {
            attempt.follow()
        }
    })
}

async fn stream_download(
    client: reqwest::Client,
    url: &str,
    package: &ToolPackage,
    mut on_progress: impl FnMut(ToolInstallProgress),
) -> Result<Vec<u8>, ToolError> {
    let mut response = client.get(url).send().await?.error_for_status()?;
    let total = response.content_length();
    if let Some(total_bytes) = total {
        if total_bytes > package.max_bytes as u64 {
            return Err("Tool package is too large".into());
        }
    }

    let mut bytes = Vec::new();
    on_progress(ToolInstallProgress {
        tool_id: package.id.clone(),
        downloaded: 0,
        total,
    });

    while let Some(chunk) = response.chunk().await? {
        if chunk.len() > package.max_bytes.saturating_sub(bytes.len()) {
            return Err("Tool package is too large".into());
        }
        bytes.extend_from_slice(&chunk);
        on_progress(ToolInstallProgress {
            tool_id: package.id.clone(),
            downloaded: bytes.len() as u64,
            total,
        });
    }

    Ok(bytes)
}

fn relative_asset_path(package: &ToolPackage) -> String {
    format!("tools/{}/{}/{}", package.id, package.version, package.asset)
}

fn resolve_remote_urls(
    base_urls: &[String],
    package: &ToolPackage,
) -> Result<Vec<String>, ToolError> {
    let candidates = if let Some(custom_url) = &package.url {
        vec![custom_url.trim().to_string()]
    } else {
        let rel = relative_asset_path(package);
        base_urls
            .iter()
            .map(|base| format!("{}/{}", base.trim_end_matches('/'), rel))
            .collect()
    };

    if candidates.is_empty() {
        return Err("No remote download URLs configured for tool package".into());
    }
    if candidates.iter().any(|url| !url.starts_with("https://")) {
        return Err("Remote tool download URL must use HTTPS".into());
    }
    Ok(candidates)
}

/// Download the package over HTTPS from configured remote sources (with ordered fallback).
async fn download_remote(
    package: &ToolPackage,
    mut on_progress: impl FnMut(ToolInstallProgress),
) -> Result<Vec<u8>, ToolError> {
    let urls = resolve_remote_urls(&manifest().base_urls, package)?;
    let client = reqwest::Client::builder()
        .redirect(https_redirect_policy())
        .timeout(Duration::from_secs(30))
        .build()?;

    let mut last_error: Option<ToolError> = None;
    for url in urls {
        match stream_download(client.clone(), &url, package, &mut on_progress).await {
            Ok(bytes) => return Ok(bytes),
            Err(error) => last_error = Some(error),
        }
    }
    Err(last_error.unwrap_or_else(|| "Tool package download failed".into()))
}

/// Fetch a package from the loopback server used in development and installer tests.
#[cfg(any(debug_assertions, test))]
async fn download_local(
    url: &str,
    package: &ToolPackage,
    on_progress: impl FnMut(ToolInstallProgress),
) -> Result<Vec<u8>, ToolError> {
    let client = reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(10))
        .build()?;
    stream_download(client, url, package, on_progress).await
}

#[tauri::command]
pub fn list_installed_tools(app: AppHandle) -> Result<Vec<String>, String> {
    let root = tools_root(&app).map_err(|error| error.to_string())?;
    list_installed_at(&root).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn load_tool_package(app: AppHandle, tool_id: String) -> Result<Option<Vec<u8>>, String> {
    let package = lookup_package(&tool_id).map_err(|error| error.to_string())?;
    let root = tools_root(&app).map_err(|error| error.to_string())?;
    load_at(&root, package).map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn install_tool_package(app: AppHandle, tool_id: String) -> Result<Vec<u8>, String> {
    let package = lookup_package(&tool_id).map_err(|error| error.to_string())?;
    let root = tools_root(&app).map_err(|error| error.to_string())?;
    let emit_progress = |progress: ToolInstallProgress| {
        let _ = app.emit(PROGRESS_EVENT, progress);
    };

    #[cfg(debug_assertions)]
    if std::env::var_os("TIO_TOOL_SOURCE").as_deref() == Some(std::ffi::OsStr::new("local")) {
        let url = format!("{LOCAL_BASE_URL}/{}", relative_asset_path(package));
        return install_at(&root, package, download_local(&url, package, emit_progress))
            .await
            .map_err(|error| error.to_string());
    }

    install_at(&root, package, download_remote(package, emit_progress))
        .await
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn uninstall_tool_package(app: AppHandle, tool_id: String) -> Result<(), String> {
    let package = lookup_package(&tool_id).map_err(|error| error.to_string())?;
    let root = tools_root(&app).map_err(|error| error.to_string())?;
    uninstall_at(&root, package).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{io::BufRead, net::TcpListener, thread};

    const VALID_WASM: &[u8] =
        include_bytes!("../../tool-packages/tools/password-generator/1.0.0/password-generator.wasm");

    // Serve one HTTP response on an ephemeral loopback port so tests run independently.
    fn serve_once(body: Vec<u8>) -> (String, thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let source = format!(
            "http://{}/tools/password-generator/1.0.0/password-generator.wasm",
            listener.local_addr().unwrap()
        );
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut request = io::BufReader::new(&stream);
            loop {
                let mut line = String::new();
                if request.read_line(&mut line).unwrap() == 0 || line == "\r\n" {
                    break;
                }
            }
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            )
            .unwrap();
            stream.write_all(&body).unwrap();
        });
        (source, server)
    }

    #[test]
    fn rejects_unknown_tool_id() {
        let err = lookup_package("non-existent-tool").unwrap_err();
        assert!(err.to_string().contains("Unknown tool package"));
    }

    #[test]
    fn rejects_tampered_package() {
        let package = lookup_package("password-generator").unwrap();
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("tools");
        let tampered = b"\0asm\x01\0\0\0different module".to_vec();

        tauri::async_runtime::block_on(async {
            let (source, server) = serve_once(tampered.clone());
            let err = install_at(&root, package, download_local(&source, package, |_| {}))
                .await
                .unwrap_err();
            server.join().unwrap();
            assert!(err.to_string().contains("integrity"));
            assert!(!tool_path(&root, package).exists());
        });

        // Also reject tampered bytes if overwritten directly on disk.
        let dir = tool_dir(&root, package);
        fs::create_dir_all(&dir).unwrap();
        fs::write(tool_path(&root, package), &tampered).unwrap();
        assert!(load_at(&root, package).unwrap().is_none());
    }

    #[test]
    fn rejects_oversized_package() {
        let package = lookup_package("password-generator").unwrap();
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("tools");
        let oversized = vec![0u8; package.max_bytes + 1];

        tauri::async_runtime::block_on(async {
            let (source, server) = serve_once(oversized);
            let err = install_at(&root, package, download_local(&source, package, |_| {}))
                .await
                .unwrap_err();
            server.join().unwrap();
            assert!(err.to_string().contains("too large"));
            assert!(!tool_path(&root, package).exists());
        });
    }

    #[test]
    fn downloads_locally_with_progress_persists_atomically_and_loads_offline() {
        let package = lookup_package("password-generator").unwrap();
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("tools");
        assert!(load_at(&root, package).unwrap().is_none());

        let mut progress_events = Vec::new();
        tauri::async_runtime::block_on(async {
            let (source, server) = serve_once(VALID_WASM.to_vec());
            let installed = install_at(
                &root,
                package,
                download_local(&source, package, |event| progress_events.push(event)),
            )
            .await
            .unwrap();
            server.join().unwrap();

            assert_eq!(installed, VALID_WASM);
            assert!(tool_path(&root, package).is_file());

            // Verify progress callbacks were emitted with expected metadata.
            assert!(!progress_events.is_empty());
            assert!(progress_events
                .iter()
                .all(|event| event.tool_id == package.id));
            let last = progress_events.last().unwrap();
            assert_eq!(last.downloaded, VALID_WASM.len() as u64);
            assert_eq!(last.total, Some(VALID_WASM.len() as u64));

            // Offline load and idempotent reinstall after server has shut down.
            assert_eq!(load_at(&root, package).unwrap().unwrap(), VALID_WASM);
            assert_eq!(
                install_at(&root, package, download_local(&source, package, |_| {}))
                    .await
                    .unwrap(),
                VALID_WASM
            );
        });
    }

    #[test]
    fn lists_installed_tools_and_uninstalls_idempotently() {
        let package = lookup_package("password-generator").unwrap();
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("tools");

        assert!(list_installed_at(&root).unwrap().is_empty());

        tauri::async_runtime::block_on(async {
            let (source, server) = serve_once(VALID_WASM.to_vec());
            install_at(&root, package, download_local(&source, package, |_| {}))
                .await
                .unwrap();
            server.join().unwrap();
        });

        assert_eq!(
            list_installed_at(&root).unwrap(),
            vec!["password-generator".to_string()]
        );

        uninstall_at(&root, package).unwrap();
        assert!(!tool_dir(&root, package).exists());
        assert!(list_installed_at(&root).unwrap().is_empty());

        // Uninstalling an already-absent package succeeds (NotFound treated as Ok).
        uninstall_at(&root, package).unwrap();
    }

    #[test]
    fn resolves_decoupled_remote_urls_and_enforces_https() {
        let package = lookup_package("password-generator").unwrap();
        let urls = resolve_remote_urls(&manifest().base_urls, package).unwrap();
        assert_eq!(
            urls,
            vec![
                "https://kyranhsiao.github.io/tio-tools/tools/password-generator/1.0.0/password-generator.wasm",
                "https://raw.githubusercontent.com/kyranhsiao/tio-tools/main/tools/password-generator/1.0.0/password-generator.wasm",
            ]
        );

        let mut custom = package.clone();
        custom.url = Some("https://cdn.example.com/custom.wasm".to_string());
        assert_eq!(
            resolve_remote_urls(&manifest().base_urls, &custom).unwrap(),
            vec!["https://cdn.example.com/custom.wasm"]
        );

        custom.url = Some("http://insecure.example.com/custom.wasm".to_string());
        assert!(resolve_remote_urls(&manifest().base_urls, &custom).is_err());
    }
}
