slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let app = MainWindow::new()?;
    let weak = app.as_weak();

    app.on_check_updates(move || {
        let weak = weak.clone();

        std::thread::spawn(move || {
            let status = check_for_updates();
            let _ = weak.upgrade_in_event_loop(move |app| {
                app.set_update_status(status.into());
            });
        });
    });

    app.run()
}

fn check_for_updates() -> String {
    const RELEASES_URL: &str =
        "https://api.github.com/repos/pingwinek-432/BrickPingwin/releases/latest";

    let response = match ureq::get(RELEASES_URL)
        .set("User-Agent", "BrickPingwin-Updater")
        .set("Accept", "application/vnd.github+json")
        .call()
    {
        Ok(response) => response,
        Err(ureq::Error::Status(404, _)) => {
            return "Nie ma jeszcze opublikowanego wydania. Gdy pojawi się pierwsza aktualizacja, zobaczysz ją tutaj.".into();
        }
        Err(error) => {
            return format!("Nie udało się sprawdzić aktualizacji: {error}");
        }
    };

    let release: serde_json::Value = match response.into_json() {
        Ok(value) => value,
        Err(error) => {
            return format!("Nie udało się odczytać informacji o wydaniu: {error}");
        }
    };

    let tag = match release.get("tag_name").and_then(|value| value.as_str()) {
        Some(tag) => tag.trim_start_matches('v'),
        None => return "GitHub nie zwrócił numeru wersji.".into(),
    };

    let latest = match semver::Version::parse(tag) {
        Ok(version) => version,
        Err(_) => return format!("Wydanie ma nieprawidłowy numer wersji: {tag}"),
    };

    let current = match semver::Version::parse(env!("CARGO_PKG_VERSION")) {
        Ok(version) => version,
        Err(_) => return "Nie udało się odczytać obecnej wersji aplikacji.".into(),
    };

    if latest > current {
        format!(
            "Dostępna jest wersja {latest}! Instalacja będzie możliwa dopiero po Twoim zatwierdzeniu. Mechanizm bezpiecznej instalacji jest jeszcze przygotowywany."
        )
    } else {
        format!("Masz aktualną wersję BrickPingwin ({current}).")
    }
}
