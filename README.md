# 🐧 BrickPingwin

BrickPingwin to projekt aplikacji do sterowania kompatybilnymi modułami LEGO i Mould King. Projekt powstaje od zera jako aplikacja natywna, z myślą o Windows, Linux i Androidzie.

Uwaga aplikacja niejest jeszcze gotowa!

## Technologie

- **Rust** – logika aplikacji.
- **Slint** – natywny interfejs użytkownika, bez HTML i WebView.
- **GitHub Actions** – w przyszłości automatyczne budowanie wydań.

## Aktualny stan

W repozytorium znajduje się pierwszy szkielet aplikacji:
- ekran startowy z wyborem systemu,
- sekcja kontrolerów,
- podstawowa konfiguracja Rust + Slint.

**Ważne:** przyciski na tym etapie są tylko elementami interfejsu. Aplikacja nie łączy się jeszcze z modułami ani padami.

## Planowane systemy

- LEGO Control+ (stare oraz nowe modóły*)
- LEGO WeDo 2.0
- LEGO Powered Up
- Mould King 4.0
- Mould King 6.0
- kontrolery PS4, Xbox One i Xbox Series X
    # *wszystkie wersje control+
## Struktura

```text
BrickPingwin/
├── Cargo.toml
├── build.rs
├── src/
│   └── main.rs
├── ui/
│   └── app.slint
└── .gitignore
```

## Planowane wydania

- Windows – EXE
- Linux – AppImage
- Android – APK

Ścieżki budowania i wymagania dla każdej platformy zostaną skonfigurowane osobno.
