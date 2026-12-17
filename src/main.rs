slint::include_modules!();

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

const RELEASE_API: &str = "https://api.github.com/repos/pingwinek-432/BrickPingwin/releases/latest";
const APPIMAGE_NAME: &str = "BrickPingwin-x86_64.AppImage";

fn main() -> Result<(), slint::PlatformError> {
    let app = MainWindow::new()?;
    let weak = app.as_weak();
    let update_url: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));

    // Automatyczne sprawdzenie przy uruchomieniu.
    {
        let weak = weak.clone();
        let update_url = Arc::clone(&update_url);
        std::thread::spawn(move || {
            let (status, url) = check_for_updates();
            if let Ok(mut stored) = update_url.lock() { *stored = url; }
            let _ = weak.upgrade_in_event_loop(move |app| {
                app.set_update_available(status.starts_with("Dostępna jest wersja "));
                app.set_update_status(status.into());
            });
        });
    }

    app.on_check_updates({
        let weak = weak.clone();
        let update_url = Arc::clone(&update_url);
        move || {
            let weak = weak.clone();
            let update_url = Arc::clone(&update_url);
            std::thread::spawn(move || {
                let (status, url) = check_for_updates();
                if let Ok(mut stored) = update_url.lock() { *stored = url; }
                let _ = weak.upgrade_in_event_loop(move |app| {
                    app.set_update_available(status.starts_with("Dostępna jest wersja "));
                    app.set_update_status(status.into());
                });
            });
        }
    });

    app.on_install_update({
        let weak = weak.clone();
        let update_url = Arc::clone(&update_url);
        move || {
            let url = update_url.lock().ok().and_then(|stored| stored.clone());
            let weak = weak.clone();
            std::thread::spawn(move || {
                let status = match url {
                    Some(url) => install_linux_appimage(&url),
                    None => "Najpierw sprawdź, czy jest dostępna aktualizacja.".to_string(),
                };
                let _ = weak.upgrade_in_event_loop(move |app| app.set_update_status(status.into()));
            });
        }
    });

    app.run()
}

fn check_for_updates() -> (String, Option<String>) {
    let response = match ureq::get(RELEASE_API)
        .set("User-Agent", "BrickPingwin-Updater")
        .set("Accept", "application/vnd.github+json")
        .call()
    {
        Ok(response) => response,
        Err(ureq::Error::Status(404, _)) => return ("Nie znaleziono opublikowanego stabilnego wydania.".into(), None),
        Err(error) => return (format!("Nie udało się sprawdzić aktualizacji: {error}"), None),
    };
    let release: serde_json::Value = match response.into_json() {
        Ok(value) => value,
        Err(error) => return (format!("Nie udało się odczytać informacji o wydaniu: {error}"), None),
    };
    let tag = match release.get("tag_name").and_then(|value| value.as_str()) {
        Some(tag) => tag.trim_start_matches('v'),
        None => return ("GitHub nie zwrócił numeru wersji.".into(), None),
    };
    let latest = match semver::Version::parse(tag) {
        Ok(version) => version,
        Err(_) => return (format!("Wydanie ma nieprawidłowy numer wersji: {tag}"), None),
    };
    let current = match semver::Version::parse(env!("CARGO_PKG_VERSION")) {
        Ok(version) => version,
        Err(_) => return ("Nie udało się odczytać obecnej wersji aplikacji.".into(), None),
    };
    if latest <= current {
        return (format!("Masz aktualną wersję BrickPingwin ({current})."), None);
    }

    #[cfg(target_os = "linux")]
    {
        let assets = release.get("assets").and_then(|value| value.as_array());
        let url = assets.and_then(|items| items.iter().find_map(|asset| {
            if asset.get("name")?.as_str()? == APPIMAGE_NAME {
                asset.get("browser_download_url")?.as_str().map(str::to_string)
            } else { None }
        }));
        match url {
            Some(url) if url.starts_with("https://github.com/pingwinek-432/BrickPingwin/releases/download/") =>
                (format!("Dostępna jest wersja {latest}. Kliknij „Zainstaluj aktualizację”, aby ją pobrać i zainstalować. Bez Twojego kliknięcia obecna wersja pozostanie bez zmian."), Some(url)),
            _ => (format!("Dostępna jest wersja {latest}, ale wydanie nie zawiera pliku {APPIMAGE_NAME}."), None),
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        (format!("Dostępna jest wersja {latest}. Automatyczna instalacja jest obecnie obsługiwana tylko dla Linux AppImage."), None)
    }
}

#[cfg(target_os = "linux")]
fn install_linux_appimage(url: &str) -> String {
    use std::os::unix::fs::PermissionsExt;
    use std::process::Command;

    let current_path = match std::env::var_os("APPIMAGE") {
        Some(path) => PathBuf::from(path),
        None => return "Nie wykryto uruchomionego pliku AppImage. Uruchom BrickPingwin z pliku .AppImage.".into(),
    };
    if !current_path.is_file() {
        return "Nie znaleziono pliku AppImage, z którego uruchomiono BrickPingwin.".into();
    }
    let response = match ureq::get(url).set("User-Agent", "BrickPingwin-Updater").call() {
        Ok(response) => response,
        Err(error) => return format!("Nie udało się pobrać aktualizacji: {error}"),
    };
    let mut temp_path = current_path.clone();
    temp_path.set_file_name(format!("{}.download-{}", APPIMAGE_NAME, std::process::id()));
    let mut file = match std::fs::File::create(&temp_path) {
        Ok(file) => file,
        Err(error) => return format!("Nie można zapisać aktualizacji obok aplikacji: {error}"),
    };
    let mut reader = response.into_reader();
    if let Err(error) = std::io::copy(&mut reader, &mut file) {
        let _ = std::fs::remove_file(&temp_path);
        return format!("Pobieranie aktualizacji nie powiodło się: {error}");
    }
    if let Err(error) = file.sync_all() {
        let _ = std::fs::remove_file(&temp_path);
        return format!("Nie udało się zapisać pobranego pliku: {error}");
    }
    drop(file);
    let mut permissions = match std::fs::metadata(&temp_path) {
        Ok(metadata) => metadata.permissions(),
        Err(error) => {
            let _ = std::fs::remove_file(&temp_path);
            return format!("Nie można sprawdzić pobranego pliku: {error}");
        }
    };
    permissions.set_mode(0o755);
    if let Err(error) = std::fs::set_permissions(&temp_path, permissions) {
        let _ = std::fs::remove_file(&temp_path);
        return format!("Nie można ustawić uprawnień pliku: {error}");
    }
    if let Err(error) = std::fs::rename(&temp_path, &current_path) {
        let _ = std::fs::remove_file(&temp_path);
        return format!("Nie można podmienić AppImage. Sprawdź uprawnienia pliku: {error}");
    }
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    match Command::new(&current_path).args(args).spawn() {
        Ok(_) => std::process::exit(0),
        Err(error) => format!("Aktualizacja została pobrana, ale nie udało się ponownie uruchomić aplikacji: {error}"),
    }
}

#[cfg(not(target_os = "linux"))]
fn install_linux_appimage(_url: &str) -> String {
    "Automatyczna instalacja jest obecnie dostępna tylko dla Linux AppImage.".into()
}
