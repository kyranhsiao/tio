use sha2::{Digest, Sha256};
use std::{
    error::Error,
    fs::{self, File},
    future::Future,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::Stdio,
    time::Duration,
};
use tauri::{AppHandle, Manager};
use tempfile::NamedTempFile;
use tokio::{io::AsyncReadExt, process::Command, time::timeout};

const GITHUB_REPOSITORY: &str = "github.com/kyranhsiao/tio";
const RELEASE_TAG: &str = concat!("v", env!("CARGO_PKG_VERSION"));
const PACKAGE_NAME: &str = "password-generator.wasm";
#[cfg(debug_assertions)]
const LOCAL_DOWNLOAD_URL: &str = "http://127.0.0.1:4174/password-generator.wasm";
const EXPECTED_SHA256: &str = include_str!("../../tool-packages/password-generator.sha256");
const PREVIOUS_SHA256: &str = "809d9f003ba9ef150d04e0a7219cb802167a7b8e9929d6179f7db911b964dc91";
const MAX_PACKAGE_BYTES: usize = 64 * 1024;
type ToolError = Box<dyn Error + Send + Sync>;

fn installed_path(app: &AppHandle) -> Result<PathBuf, ToolError> {
    Ok(app
        .path()
        .app_local_data_dir()?
        .join("tools")
        .join(PACKAGE_NAME))
}

fn verified(bytes: &[u8], allow_previous: bool) -> bool {
    if bytes.len() > MAX_PACKAGE_BYTES || !bytes.starts_with(b"\0asm\x01\0\0\0") {
        return false;
    }
    let digest = format!("{:x}", Sha256::digest(bytes));
    digest == EXPECTED_SHA256.trim() || (allow_previous && digest == PREVIOUS_SHA256)
}

/// Load a verified package from disk, optionally preserving the previous installed version.
fn load_at(path: &Path, allow_previous: bool) -> Result<Option<Vec<u8>>, ToolError> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    let mut bytes = Vec::new();
    Read::take(file, MAX_PACKAGE_BYTES as u64 + 1).read_to_end(&mut bytes)?;
    Ok(verified(&bytes, allow_previous).then_some(bytes))
}

/// Download the pinned module and publish it atomically only after verification.
async fn install_at(
    path: &Path,
    download: impl Future<Output = Result<Vec<u8>, ToolError>>,
) -> Result<Vec<u8>, ToolError> {
    if let Some(bytes) = load_at(path, false)? {
        return Ok(bytes);
    }

    let bytes = download.await?;
    if !verified(&bytes, false) {
        return Err("Tool package failed integrity verification".into());
    }

    let directory = path.parent().ok_or("Missing installation directory")?;
    fs::create_dir_all(directory)?;
    let mut pending = NamedTempFile::new_in(directory)?;
    pending.write_all(&bytes)?;
    pending.persist(path)?;
    Ok(bytes)
}

/// Download the release asset with the local GitHub CLI's existing authentication.
async fn download_github() -> Result<Vec<u8>, ToolError> {
    // Finder does not normally inherit Homebrew's PATH.
    let program = [
        Path::new("/opt/homebrew/bin/gh"),
        Path::new("/usr/local/bin/gh"),
    ]
    .into_iter()
    .find(|path| path.is_file())
    .unwrap_or_else(|| Path::new("gh"));
    let mut child = match Command::new(program)
        .args([
            "release",
            "download",
            RELEASE_TAG,
            "--repo",
            GITHUB_REPOSITORY,
            "--pattern",
            PACKAGE_NAME,
            "--allow-escape-sequences",
            "--output",
            "-",
        ])
        .env("GH_PROMPT_DISABLED", "1")
        .env("GH_NO_UPDATE_NOTIFIER", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
    {
        Ok(child) => child,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Err("githubCliMissing".into())
        }
        Err(error) => return Err(error.into()),
    };
    let stdout = child.stdout.take().ok_or("Missing GitHub CLI output")?;
    timeout(Duration::from_secs(30), async {
        let mut bytes = Vec::new();
        stdout
            .take(MAX_PACKAGE_BYTES as u64 + 1)
            .read_to_end(&mut bytes)
            .await?;
        if bytes.len() > MAX_PACKAGE_BYTES {
            return Err("Tool package is too large".into());
        }
        if !child.wait().await?.success() {
            return Err("githubDownloadFailed".into());
        }
        Ok(bytes)
    })
    .await
    .map_err(|_| "githubDownloadFailed")?
}

/// Fetch a package from the loopback server used in development and installer tests.
#[cfg(any(debug_assertions, test))]
async fn download_local(source: &str) -> Result<Vec<u8>, ToolError> {
    let mut response = reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(10))
        .build()?
        .get(source)
        .send()
        .await?
        .error_for_status()?;
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        if chunk.len() > MAX_PACKAGE_BYTES - bytes.len() {
            return Err("Tool package is too large".into());
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

#[tauri::command]
pub fn load_password_generator(app: AppHandle) -> Result<Option<Vec<u8>>, String> {
    installed_path(&app)
        .and_then(|path| load_at(&path, true))
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn install_password_generator(app: AppHandle) -> Result<Vec<u8>, String> {
    let path = installed_path(&app).map_err(|error| error.to_string())?;
    #[cfg(debug_assertions)]
    if std::env::var_os("TIO_TOOL_SOURCE").as_deref() == Some(std::ffi::OsStr::new("local")) {
        return install_at(&path, download_local(LOCAL_DOWNLOAD_URL))
            .await
            .map_err(|error| error.to_string());
    }
    install_at(&path, download_github())
        .await
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn uninstall_password_generator(app: AppHandle) -> Result<(), String> {
    let path = installed_path(&app).map_err(|error| error.to_string())?;
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{io::BufRead, net::TcpListener, thread};

    // Serve one response on an ephemeral loopback port so tests can run independently.
    fn serve_once(body: &'static [u8]) -> (String, thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let source = format!(
            "http://{}/password-generator.wasm",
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
            stream.write_all(body).unwrap();
        });
        (source, server)
    }

    #[test]
    fn rejects_tampering_and_loads_installation_when_server_is_offline() {
        const VALID: &[u8] = include_bytes!("../../tool-packages/password-generator.wasm");
        const TAMPERED: &[u8] = b"\0asm\x01\0\0\0different module";
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("tools/password-generator.wasm");
        assert!(load_at(&path, true).unwrap().is_none());

        tauri::async_runtime::block_on(async {
            let (bad_source, bad_server) = serve_once(TAMPERED);
            assert!(install_at(&path, download_local(&bad_source))
                .await
                .unwrap_err()
                .to_string()
                .contains("integrity"));
            bad_server.join().unwrap();
            assert!(!path.exists());

            let (source, server) = serve_once(VALID);
            assert_eq!(
                install_at(&path, download_local(&source)).await.unwrap(),
                VALID
            );
            server.join().unwrap();
            assert_eq!(load_at(&path, true).unwrap().unwrap(), VALID);
            assert_eq!(
                install_at(&path, download_local(&source)).await.unwrap(),
                VALID
            );
        });

        fs::write(&path, TAMPERED).unwrap();
        assert!(load_at(&path, true).unwrap().is_none());
    }

    #[test]
    #[ignore = "Requires an accessible GitHub release and authenticated GitHub CLI"]
    fn installs_verified_github_release_asset() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("tools").join(PACKAGE_NAME);
        let bytes = tauri::async_runtime::block_on(install_at(&path, download_github())).unwrap();
        assert_eq!(load_at(&path, false).unwrap().unwrap(), bytes);
    }
}
