# Kontra

Bass-Trainer für KDE Plasma: hört am echten Bass zu (Klinke, Interface), Tab-Lane, Tabulatur und Noten laufen mit,
Rückmeldung zu Ton und Timing. Lernen oder einfach Lieder spielen. [MIT-Lizenz](LICENSE).

Stand: vor 0.1, noch kein Release. Import, Üben, Lektionen, Gehör und Effekte sind gebaut; offen sind
Prüfungen an echten Geräten ([Issues](https://git.arianw.de/shrippen/Kontra/issues)). Die Erkennung erfüllt die Lastenheft-Ziele auf
synthetischen Aufnahmen, auf echten noch nicht.

## Funktionen

- Import: Guitar Pro 3–8, MIDI, MusicXML, MuseScore; Weitergabe als [`.kontra`-Paket](FORMAT.md)
- Modi Frei spielen, Durchlauf, Warten, Werkstatt (Schleife, Tempo); Auswertung nach dem Lauf
- Ansichten Tab-Lane, Tabulatur, Noten, Klaviatur
- Stimmgerät, Latenz-Kalibrierung, Backing-Track in anderem Tempo
- [Lektionen und Kurse](lessons/README.md), Gehörbildung
- Effektkette mit CLAP- und VST3-Plugins
- Songsuche bei Songsterr (öffnet die Seite im Browser); „Stück wünschen“ über einen LLM-Anbieter deiner Wahl

## Bauen

```sh
./start.sh                                       # App bauen und starten (System-Qt oder /opt/qt)
cargo test --workspace --exclude kontra-app      # Kern, ohne Qt
cargo run -p kontra-cli -- korpus check          # Erkennungsqualität (LH-NF-02/03)
sudo scripts/setup-qt-env.sh && . scripts/qt-env.sh
cargo run -p kontra-app                          # App (Qt 6.10, Kirigami, Kante)
```

## Update-Hinweis

Beim Start fragt Kontra höchstens einmal am Tag `https://shrippen.github.io/versions.json` ab (ein GET, Kennung
„Kontra/<Version>“, keine Cookies oder Parameter) und zeigt auf der Startseite einen Hinweis mit Link, wenn dort eine
neuere Version steht. Es lädt nichts herunter. Ohne Netz bleibt es still. Abschaltbar unter Einstellungen; aus im
Flatpak (`FLATPAK_ID`), in Läufen mit `--input-file` und in Screenshots ohne `--update-answer FILE`.

## Ausprobieren ohne Bass

```sh
kontra-cli render testdata/demo/etude-1.mid take.wav --lead-in 2.4 --wrong-every 7
kontra --open testdata/demo/etude-1.mid --input-file take.wav --autoplay --mode song
```

## Bass aus einem Song entfernen (optional)

Kontra kann den Bass aus einem Backing-Track entfernen, wenn [Demucs](https://github.com/adefossez/demucs) (MIT)
installiert ist. Kontra liefert nichts davon mit und ruft nur das Programm auf.

```sh
pipx install demucs          # oder: pip install --user demucs
pipx inject demucs numpy     # Demucs braucht numpy, zieht es aber nicht mit (12.10.2026)
```

Gemessen (12.10.2026, Demucs 4.1.0, Song von 4:11): 17 s mit Grafikkarte (RTX 3090), 92 s nur auf dem Prozessor
(24 Threads). Am 14.10.2026, Song von 4:00: 212 s auf 4 Kernen.

Beim ersten Lauf lädt Demucs sein Modell (rund 80 MB). Danach auf der Übungsseite „Bass der Aufnahme entfernen“
einschalten; das Ergebnis wird zwischengespeichert. Liegt Demucs außerhalb von `PATH` und `~/.local/bin`, zeigt
`KONTRA_DEMUCS=/pfad/zu/demucs` darauf.

## Aufbau

```text
crates/app       Qt-App (QML, Kirigami, Kante über cxx-qt)      crates/cli   Kommandozeile
crates/appcore   Qt-freier App-Kern (Einstellungen, Texte, Bibliothek)
crates/session   Transport, Modi, Bewertung, Fortschritt, Live-Üben
crates/engine    Audio-Ein-/Ausgabe, Analyse-Thread, Player, Testkorpus
crates/content   Import Guitar Pro 3–8, MIDI, MusicXML, MuseScore; Lektionen, Generator
crates/dsp       Tonhöhe (YIN + Phasenverfeinerung), Anschläge, Stimmgerät, Resampler, Synth
crates/stretch   Time-Stretch (Phasen-Vocoder)     crates/drivers  cpal, Audiodateien
crates/model     gemeinsame Typen
```

## Dokumente

- [Konzept](planung/KONZEPT.md) mit Analyse von Rocksmith und Synthesia und den Entscheidungen
- [Lastenheft](planung/LASTENHEFT.md) · [Personas](planung/PERSONAS.md) · [QA-Journeys](planung/QA.md) · [Issues](https://git.arianw.de/shrippen/Kontra/issues)
- [Architektur](ARCHITECTURE.md) · [Release-Schritte](RELEASE.md) · [Arbeitsregeln](agent.md)
