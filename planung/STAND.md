# Arbeitsstand

Übergabe zwischen Sitzungen. Stand: 2026-12-22. Was erledigt ist, steht in Lastenheft und Roadmap; hier steht
nur, was offen ist und wo es liegt.

## Übergabe (22.12.2026, aus der Cloud: Reste des Lastenhefts)

Eigentümer: „setze möglichst alles vom lastenheft um“. Offen auf Gitea, warten auf Merge durch den Eigentümer:
#382 (L11, Swing importierter Partituren), #383 (L8, Fehlversuche je Ruf), #384 (A3, `rests=4:2`). #378 ist auf den
Stand von `main` gebracht, die Messung am Scarlett fehlt weiter.

- Neue `pub` zur Freigabe: `Arrangement::{swung, written_tick}` (#382); `kontra_session::answer_rates`,
  `BackingTrack::interleaved_softer`, `Core::call_hidden_json`, `UiEvent::PassComplete.pass`, QML `TabCover`,
  `callHidden` als JSON (#383); `exercise::Breath` und die Felder `breath` (#384).
- Am Bass und mit echten Dateien prüfen: Swing aus fremden GP3/GP4-Dateien (keine Testdatei), Ruf und Antwort mit
  echter Begleitspur.
- Eine Stildatei (`.mss`) im `.mscz` wird für Swing nicht gelesen.

## Übergabe (26.11.2026: Runde 23 umgesetzt)

Eigentümer: Runde 23 beantwortet, „diese Runde umsetzen, dann eine QA-Runde mit allen Personas“. In `main`: #364–#371
(Übergabe, Audit Welle 3, Reste der Reviews), #372 (Antworten Runde 23), #373 (`ARCHITECTURE.md`, Soll-Aufbau; vom
Eigentümer bestätigt), #374 (Kleinigkeiten der Reviews, `PieceOpener.qml`), #375 (`.xml` nur, wenn MusicXML;
Speicherfehler von Quiz, Gehörstatistik und Plugin-Liste werden gemeldet), #376 (Gerätetypen in `model`), #377 (Session
kapselt Engine- und Treibernamen), #379 (LH-NF-15: 70 ms ab E1 auch für `line-5` und `hum-line`), #380 (QA-Werkzeug:
`qa-session.sh start/stop`, `qactl.py shot/click/key/type/drag/hover`, `actions.log`).

Offen:
- #378 („Bass hören“ im Gehörtraining, LH-EIN-18): Review ohne offenen Code-Fund; das **Wichtig** ist die Messung
  am Scarlett (Latenz, Xruns, Hörprobe J-A5 Schritt 5). Nachts messen (Runde 22/23 freigegeben), Werte in den PR,
  Abschlussrunde, mergen. Worktree `~/.cache/claude/kontra-wt/ear-bass` ist entfernt; Branch `ear-bass` auf Gitea.
- QA-Runde mit allen Personas (Skill `qa-personas`): Die Tester starten aus einer Sitzung in `~/Hacking/eigene`
  (Eigentümer muss sie starten). Höchstens drei Personas je Runde; zuerst Probelauf mit P1 und drei Aufgaben. P8 nur
  in der Windows-VM, Freigabe offen. Fenster mindestens 1296×792: `--size 1366x800`.
- Fund 10, Rest: 29 Korpus-Werkzeuge der CLI (`ENGINE_NAMES_PASSED_ON`) kapseln; Engine-Typen in Signaturen
  (`Rig::player/clock/poll`, `Practice<O: Output>`, `recent_scores` mit `RecentFile` aus drivers), die der
  Schichtentest nicht sieht.
- Flackernde Tests unter Last (Wanduhr): `c4_ear::notes_during_the_prompt_do_not_count`,
  `learn::tests::the_course_is_read_once_for_the_page`.
- Der Lauf durch verknüpfte Ordner prüft jedes `.xml` bei jedem Lauf neu (bis 4 KB, kein mtime-Zwischenspeicher).
- LH-NF-15: `hum-line` hat nur 2 ms Reserve (Raster 10,7 ms im Korpus); Nachkorrekturen der Tonhöhe synthetisch
  +33 % (echte Aufnahmen unverändert). Am Bass nicht gespielt.
- Neue `pub` zur Freigabe in der nächsten Runde (#374–#380): QML `PieceOpener` (`ctl`, `current`, `showRequested`,
  `openPiece`, `openNext`, `trackToChoose`); `FileKind::of_file`; `kontra_model::{DeviceInfo,
  Connection, Direction, MidiPort, Priority, NULL_DEVICE}`, `kontra_session::{list_devices,
  list_midi_inputs, audio_priority}`; nach `kontra_model` verschoben: `Shaping` (`clamped`), `Limit` (`amount`),
  `SHAPING_RANGE_DB`, `PluginFormat`, `PortLayout`, `PluginInfo`, `ParamInfo`, `ScanReport`, `BrokenFile`,
  `ProbeCommand`, `PluginGroup`, `group_of_effect`, `group_of_plugin`, `BeatGrid`, `Http`, `HttpError`,
  `HTTP_TIMEOUT`, `SecretStore`, `SecretError`, `MemoryStore`, `SeparatorError`; Session `Gains`, `PluginBank`
  (`new`, `with_rack`, `with_crash_marker`), `PluginRack`, `PluginProblems` (`get`, `note`, `clear`, `revision`),
  `PendingSpec` (`poll`, `info`), `describe_plugin_later`, `BackingTrack::load`, `beat_grid`, `EngineError`,
  `PluginError`, `PluginReport`, `inspect`, `render_file`. `pub(crate)`: `live::signed`, `tell_save`,
  `BackingTrack::{save, with_bass_of, interleaved}`, `Core::ear_mix` (#378).

## Übergabe (14.11.2026, Abend: Code-Audit und Behebung)

Eigentümer: Audit und Strukturprüfung freigegeben, dann „alles umsetzen und fixen“ (alle zehn Funde aus `AUDIT.md`,
je Fund ein PR). In `main`: #350 (Strukturprüfung in der CI, `structure.baseline`), #352 (`AUDIT.md`), #351 (Fund 5:
`Main.openPiece`, Übungen und Auswertung führen zur Spurfrage), #353 (Fund 3: Ordner-Import liest `.kar`), #354
(Fund 2: `kontra_model::read_note`, Lektionen nehmen `F♯`), #355 (Fund 8: `openDemo`, `extraNote`, `lib.rs.test`
entfernt; `UiEvent::Extra` bleibt für die Journeys c5/e3), #356 (Fund 4: `KorpusSet::requirement_misses`, Raum-Onset
in der CLI 10 statt 30 ms nach LH-NF-02; Messwerte unverändert).

- Welle 2 in `main`: #357 (Fund 7a), #358 (Fund 1a), #360 (Fund 1b), #361 (Fund 7b), dazu #359 (KI-Anbieter in
  den Einstellungen). Welle 3 und die Reste aus den Reviews: siehe Übergabe vom 25./26.11.

## Übergabe (14.11.2026, Vormittag bis Abend: Runde 22 umgesetzt, Seitenaufbau)

In `main`: #339 (Antworten Runde 22 in der Roadmap), #340 (Werkstatt unter 820 px niedrig), #341 (Wunschstücke mit
laufender Nummer), #342 (B8: Seitentitel als Name des fokussierten Bereichs, im Fenster über AT-SPI geprüft), #343
(Beobachtung „Abdämpfen“; Übungen mit Ziel Abdämpfen sitzen erst ab drei Vierteln; `Run::muted_in_time`), #344
(Bibliothek öffnet schneller), #345 (Lernen baut den Kurs einmal), #347 (Lernen baut spätere Kapitel nach dem
ersten Bild), #348 (Kante #179: Knöpfe bauen Schatten, Fokusring und Symbol erst bei Bedarf). Messwerte unter N6 in
der Roadmap.

Offen:
- `pub` von #341–#343 vom Eigentümer freigegeben (14.11., im Gespräch). Neu seit #347: `LearnPage.chaptersFirst`,
  `LearnPage.built` (QML).
- `mute`: Das Ziel „Abdämpfen“ (`rests`) haben die Staccato-Übungen 151/152 und alle Übungen mit Pausen. Empfehlung
  an den Eigentümer (14.11.): so lassen, die Pausen-Übungen nennen dasselbe Ziel; Antwort offen. J-B8 und J-C12 nicht
  im Fenster neu gespielt.
- N6 weiter (#347 Lernen, Kante #179/#348 Knöpfe): Übungen (Generator, etwa 90 ms; ein späterer Aufbau verschöbe nur
  das Stocken in die Einblendung), Griffbrett (`startTuner` 58 ms im GUI-Thread, in der qa-session mit Datei; am
  Scarlett messen), Start. Messung mit Zeitstempeln in `Main.show()` (`console.warn`, `QT_FORCE_STDERR_LOGGING=1`,
  sonst landet die Ausgabe im Journal), Release-Build in der qa-session, Klicks über xdotool. Die Last anderer
  Sitzungen (Load bis 41) verfälscht die Wanduhr; für einzelne Bauteile die CPU-Zeit vieler Erzeugungen messen
  (`time` um `qmltestrunner`).
- `crates/app/qml/Kante/.kante-version` sagt `HEAD` statt `main` (Sync aus einem Worktree auf Kantes `origin/main`,
  #348); der nächste Sync aus einem Checkout auf `main` behebt das.
- Kante (Bestand): `KanteTableHeader.qml:58` warnt „Cannot read property 'verticalCenter' of null“, wenn sich die
  Spalten ändern (Bibliothek schmal/breit, `tst_librarytable`).
- Hardware: Claude darf das Scarlett nachts allein nutzen (Runde 22, ohne Kabel vom Ausgang in den Eingang); N5
  und die Messungen unter PipeWire stehen noch aus.

## Übergabe (14.11.2026, später in der Nacht: Tastatur in der Bibliothek, Ruf und Antwort)

In `main`: #331 (Bibliothek baut sich beim Lesen höchstens einmal je Sekunde neu auf, Q14), #332 (Baum und
Tabelle je ein Tab-Halt, K1; drei Review-Runden: Stopp-Zeile außerhalb der angelegten Zeilen, Wegrollen),
#333 (QA-Runde J-C12 „Ruf und Antwort“: C1–C4, `kontra-cli render --call-response`), #334 (Seitentasten nach dem
Wegrollen; Tasten im Tag-Feld bleiben dort); Kante #174 (Screenreader drücken Segmente, Tabs und das „×“ eines
Hinweises; vorher war der Übungsmodus über AT-SPI nicht wählbar), in Kontra mit #333. Danach #336 (QA-Runde J-B8
„Abdämpfen“: bestanden, „-0 Cent“ behoben, `kontra-cli render --ring`) und #337 (kein „-0“ in der Live-Ausgabe der
CLI).

Offen:
- Neue `pub` (QML), in Runde 22 freigegeben: `LibraryTable.focusIndex`, `stopIndex`, `focusRow()`, `pageRows`,
  `pageKey()`, `wrapsRows()`, `within()`, `claimFocus()`; `LibraryTree.focusIndex`, `stopIndex`, `focusEntry()`,
  `wrapsEntries()`, `within()`, `claimFocus()`, `hadFocus`, `focusItem` (die Fokus-Teile kamen in den Review-Runden
  dazu und stehen nicht im PR-Text von #332); `Metas`/`Known` in appcore (#331, `pub(crate)`).
- Kante ohne Press-Aktion für Screenreader (in Kontra nicht benutzt): `KanteAgenda`, `KanteWeekTimeline`,
  `KanteWeekView`, Entfernen in `KanteBandEditor`, `KanteSongMap` (ListItem); `KanteCallout` prüft `enabled` nicht
  (Kleinigkeit aus Kante #174).
- J-C12 über Mikrofon (der Ruf darf nicht als Treffer zählen) nur im Test geprüft, nicht im Fenster; J-B8 Karl
  (Mikrofon) nicht gespielt.
- Runde 22 beantwortet und umgesetzt (siehe oben).
- Bestand aus #337: `kontra-cli tune` („-0.0 ct“) und `kontra-cli check` („-0 ms“) schreiben noch eine negative Null.

## Übergabe (14.11.2026, Nacht: QA Bibliothek und „Stück wünschen“)

QA-Runden in der Roadmap unter „QA-Runden“ (14.11. J-C13, 13./14.11. J-B9). In `main`: #325 (vier Befunde der
Bibliothek, `qa-session.sh --downloads`), #326 (Titel, Interpret und Tempo ungeöffneter Dateien im Hintergrund,
verschobene Dateien wiedergefunden; LH-BIB-18 geändert), #327 (Modell-Liste, Wunsch-Dialog bleibt bis zum Stück,
Tonart im Titel einmal), #328 (Anbieter-Dialog statt Stapel); Kante #172 (Pfeile in `KanteTabBar`), in Kontra mit
#329.

Offen:
- Runde 22 beantwortet (siehe oben).
- Nur in der QA-Sitzung: Der Qt-Ordnerdialog ohne Portal nimmt den markierten Unterordner statt des geöffneten.
- Bestand aus Review #327: weitere `if` ohne Klammern in `PieceWish.qml` (aus #320).
- Die Punkte der Übergabe vom 13.11. unten gelten weiter (Hardware, Geräte im GUI-Thread, Seitenaufbau; in der
  ROADMAP N5 und N6).

## Übergabe (13.11.2026, Nacht: Übergänge, Mixer als Glasebene, FPS)

In `main`: #301 (eine Lesebreite für alle Seiten), #302 und #305 (Übergänge: Start ohne Springen, Seitenmenü
folgt sofort, Notenzeilen ohne Seitwärtsgleiten), #303 (Übungsseite lädt Teile erst bei Bedarf), #304, #306
(Mixer als Glasebene über den Noten, F5 in einem Schritt), #307/#308 (CI unter Rust 1.100: Clippy und neues
Cargo-Layout der Testprogramme), #309 (Bluetooth-Prüfung blockiert den Start nicht mehr), #310
(Gerätelisten im Hintergrund), #311 (Kante: lange Titel in Einstellungszeilen umbrechen); Kante #157–#160.
FPS-Analyse und Messwerte in der Roadmap unter „QA-Runde 12./13.11.2026“.
Danach in derselben Nacht: #313 (Seitenleiste nach der Präsentation wieder mit „Seitenleiste schließen“ und voller
Breite; Tab-Beschriftung wächst in der Präsentation, Kante #163; QA-Läufe listen beim Start keine Geräte), #314
(Tempo mit einem Tab-Halt, Kante #164); Kante #161 (Titelbreite nach #160) kam aus einer anderen Sitzung (Kaiwa).

Offen:
- Am echten System (PipeWire) nicht gemessen: Abspielen und Einstellungen öffnen; die Messungen liefen in der
  qa-session (ALSA ohne PipeWire), wo das Auflisten der Geräte 200–700 ms kostet.
- `tick_standby` (alle 5 s ohne Gerät am Kabeleingang) und `watch_lost` (alle 2 s bei verlorenem Eingang) listen
  die Geräte weiter im GUI-Thread (Bestand aus #310). Umstellen auf die Hintergrundliste ändert, wann der Standby
  echte Geräte öffnet: erst mit Hardware prüfen.
- Aufbau der Seiten dauert 150–300 ms (Lernen, Griffbrett, Üben, Einstellungen); ohne QML-Profiler (in der App
  nicht eingeschaltet) nicht weiter zerlegt.
- `SidebarInset.openWidth` nach Start im schmalen Fenster: das erste Breitwerden legt je Bild neu aus (einmal je
  Sitzung, Kleinigkeit aus #305).
- Freigegeben (Eigentümer, 12.11.: „neue schnittstellen sind freigegeben“): die neuen `pub` aus #301–#304
  (u. a. `LevelAdvice.fit`, `SidebarInset.edge`/`margin`/`ready`/`restMs`, `NotesArea.content`/`glides`,
  `PracticeFooter.practice`, `Main.resizing`, `PracticePage.unfolded`/`openAlign()`/`openBacking()`/`views`,
  `SummaryLayer`).
- In Runde 23 freigegeben, neue `pub`: `NotesArea.overlay`/`notesLayer`, `SidebarInset.drawer`/`target`/`offset`/
  `openWidth`/`collapsedWidth` (#305, #306), `MixerCard` als `KanteGlassPanel` (`open`, `maxHeight`,
  `blurSource`; #306), `Core::relist_devices`, `Core::devices_poll` (#310); Kante:
  `grown`, `layoutSpacing`, `layoutMinBarWidth`, `KanteGlassPanel` mit Tokens `glass`, `glassDense`,
  `shape.glassBlur`.
- Eigentümer bestätigen: der Mixer deckt bis 60 % der Notenfläche ab (#306).
- B8 (P7): entschieden in Runde 22, umgesetzt mit #342.
- Neue `pub` seit #312: `CollapseBack.drawer` (QML), `Core::list_devices_early` (#313); Kante `labelScale`.

## Übergabe (12.11.2026: eine Audio-Engine über alle Modi)

In `main`: #285 Lautstärke-Rampe, #286 Neu-Basis von Ein- und Ausgang, #287 `Rig` mit Stimmgerät und
Bereitschaft, #288 Lauf und „Erneut versuchen“, #289 Gehör und Kalibrierung, #290 appcore gibt die Geräte von
Modus zu Modus weiter. Befund und Messung in der Roadmap unter „Entscheidungen Runde 20“.

Offen:
- J-A5 Schritt 5 am Scarlett mit dem Ohr: Wechsel zwischen Bereitschaft, Stimmgerät und Lauf bei „Bass hören“
  ohne hörbare Lücke (gemessen: Ausgang läuft durch, Übergabe 2,1–2,3 ms, 0 Xruns).
- In Runde 23 freigegeben: die neuen `pub` aus #285 bis #290 (`Player::rebase`, `Input::rebase`, `Event::Rebased`,
  `Rig` samt `RigOutput`, `OnOutputError`, `InputTap`, `on`/`into_rig` der Modi, `Practice::into_output`) und die
  Frage zum Gehörtraining mit „Bass hören“: Runde 23 entschieden, umgesetzt in #378.
- Der Loopback öffnet weiter eigene Geräte (seine Aufnahme hängt am ersten Sample).
- Hardware-Prüfungen mit `kontra-cli check` immer mit `--input`/`--output` des Scarletts: der Systemstandard für
  die Ausgabe ist die eingebaute Karte (IEC958).

## Übergabe (11.11.2026, Abend: Runde 20)

In `main`: #278 Hinzufügen ohne Warten, #279 USB-Eingang Instrument/Mikrofon in den Einstellungen, #280
Plugin-Fenster unter Windows (Win32, in der VM geprüft), #281 Flatpak sieht Plugins und öffnet ihre Fenster, #282
R3-Messung (Verzögerung je Ton, lange Takes) mit Befund in der Roadmap unter R3, #283 eine Plugin-Instanz für alle
Player (Runde 20, Punkt 4: Option A), #284 Messung des Wechsels (`check --steps switch`: mindestens 31–42 ms stumm).

Offen:
- R3 nach der Messung: Stempel, die verlorene Blöcke mitzählen, und ein Start ohne Einschwingen; zwei Geräte
  (eingebaute Karte und Scarlett) messen, braucht die Freigabe des Eigentümers.
- Am Gerät nicht geprüft: ein echtes Plugin mit eigenem Fenster (Linux, Windows, Flatpak), die USB-Zeile mit
  einem echten Kabel.
- Runde 20 erledigt bis auf den Umbau „eine Audio-Engine über alle Modi“ (Eigentümer 11.11., Plan A bis E in
  der Roadmap); A ist #285 (Lautstärke-Rampe, Branch `gain-ramp`), B (Neu-Basis der Zeit beim Anhängen) folgt.
  Die `pub`-Schnittstellen aus #279 bis #284 sind freigegeben.

## Übergabe (11.11.2026, Nacht: Effekte, Plugins, Windows)

Auftrag des Eigentümers (10.11. abends): freie Punkte der Roadmap, Effekte auf dem Instrument mit CLAP und VST3;
VM und Scarlett freigegeben, Ausgang per Kabel im Eingang.

In `main`: #252 (Plan FX1–FX6, LH-EIN-19 bis -21), #250 Effektkette, #248 CLAP, #256 VST3, #257 Kette im Mixer,
#262 Plugins in der Kette (Suche je Datei in eigenem Prozess, `plugins.json`), #264 (alter Ladefehler, Werte je
Sprache), #265 (Latenz der Kette im Mixer, FX1 fertig); #249 R3 erster Schritt (Gerätestempel), #251, #254 USB-Mikrofon, #255, #258 und #260 Stimmgerät
mit „Bass hören“, #259 ASIO in beide Richtungen am selben Treiber, #261, #263 `qactl press` mit AT-SPI 2.62.

Wartet auf den Eigentümer:
- #253 Win5 (Installer, ZIP, Update-Hinweis): Review ohne Wichtig, CI grün; ändert `.github/workflows/` und
  `packaging/`, braucht die Bestätigung in Worten. Fragen dazu in Runde 19.
- Runde 19 (Entscheidungs-Artefakt, Dokument `antworten/runde-19`): #253, Update-Suche, Marke „VST3“, abstürzende
  Plugins, Voreinstellungen je Kette, USB-Instrumentenkabel, R3 weiter, L1, `pub`-Liste der Nacht, nächster Schwerpunkt.

Offen aus der Nacht:
- Am Gerät nicht geprüft: alles, was „Bass hören“ braucht (Effekte, Plugins, Latenzzeile, Stimmgerät mit Mithören,
  Hörprobe Begrenzer). Das Kabel vom Ausgang in den Eingang hätte rückgekoppelt. Vor einer Hörprobe das Kabel ziehen.
- Plugins laden im UI-Thread und im Kontra-Prozess (Frage in Runde 19); Werte ohne Einheit; Plugin-Schlüssel in
  „Effekt hinzufügen“ sind Positionen der letzten Suche (#265, Kleinigkeit).
- Windows-VM: aus, Scarlett wieder am Host (Ein- und Ausgang unter PipeWire da). Die geplanten Aufgaben der Nacht sind
  gelöscht; `KontraCli`, `KontraTest`, `KontraTestSw` bleiben. Messungen in der ROADMAP (R3, Win2).

## Übergabe (10.11.2026, Mithören und Windows)

In `main`: #228 (Kante 1.76.2, ruhende versteckte Ansichten), #229 (Kleinigkeiten), #230 (Overdrive, Stereobreite,
Begrenzer, LH-EIN-17), #231 („Bass hören“ in der Seitenleiste, Geräte bleiben im Leerlauf offen, Einstellungen
wirken zur Laufzeit, LH-EIN-18), #232 (Hinweis ohne Eingang), #235 (Ersatz-Angebot endet mit dem Warten;
Dateinamen, die kein UTF-8 sind, werden mit Grund abgelehnt); Kante #131 (1.76.2), #132.

Windows (LH-NF-17, Roadmap „Multiplattform: Windows“) in `main`: #233 (Plan, P8, J-A6, Rust-Kern), #234
(Datenordner, Datei-URLs, Job Object, Clippy, Stem-Tests).

Runde 18 ist beantwortet (10.11.; Roadmap „Entscheidungen Runde 18“): #236 gemerged, die Windows-Jobs zählen
für `github / test`; App-ID `io.github.shrippen.Kontra`, Laufzeit 6.11.

Offen daraus:
- Summenbegrenzer (LH-WIE-06): gebaut (#244); Hörprobe und Xruns am Gerät stehen aus.
- Win2 läuft (Roadmap „Win2“): WASAPI und ASIO gehen in der libvirt-Maschine `win` (Snapshot `vor-kontra`,
  Bauwerkzeuge in `C:\KontraDev`, Hilfen in `scripts/win-vm/`). Die Maschine ist seit 10.11. mittags aus (der
  Eigentümer braucht den Arbeitsspeicher); vor weiteren Tests fragen, dann starten und das Scarlett durchreichen
  (README dort). Offen: Latenz mit Kabel, MIDI, Messung auf echtem Windows, ein kaputter ASIO-Treiber reißt Kontra
  mit, ein Echtzeit-Test war in der VM unter Last einmal rot (Roadmap „Win2“).
- `pub`, in Runde 23 freigegeben: `kontra_drivers::monitor_rate` (über `kontra_engine` weitergereicht).
- Win5: Inno Setup und ZIP, Update-Hinweis (LH-ALL-07). Signierung zurückgestellt.
- Kaiwa und hansei: App-IDs auf `io.github.shrippen.*` (eigene PRs dort).
- `pub`: Die Liste der Runde 18 ist freigegeben, samt der dort am 10.11. nachgetragenen `Core::imported_text`,
  `kontra_appcore::BackingChange` und `Core::set_backing` mit `Result<BackingChange, String>`. Neu seither, für
  Runde 23 (freigegeben): `kontra_dsp::OutputLimiter` (#244).

In `main` seit der ersten Fassung: #237 bis #243 (Kirigami auf Englisch, Flatpak-Lint, „Klinke direkt“ nimmt die
eingebaute Karte, alter Abgleich geht mit dem Backing-Track, Gehör-Liste begrenzt, Auswertung bleibt beim Wählen
einer Aufnahme).

Offene Kleinigkeiten aus den Reviews vom 10.11.:
- Nach dem Wählen einer Aufnahme bei fertigem Lauf bleibt die Auswertung, die Position springt aber an den Anfang
  (#242).
- Die Brücke (`crates/app/src/bridge/`) hat keine Tests; was die Seite nach `set_backing` zeigt, ist nur gelesen.

Stand unter Windows:
- Kern: alle Tests grün auf `windows-latest` (MSVC) und lokal unter Wine.
- App: baut, Tests grün, Einstellungsseite rendert im echten Fenster richtig (Segoe UI, Kante-Stil, Fusion als
  Controls-Stil). Der gepackte Ordner (141 MB, Artefakt 57 MB) startet mit leerem `PATH`, bringt Qt, Kirigami samt
  Übersetzungen und die Visual-C++-Laufzeit mit.
- Lokal prüfen: `KONTRA_WIN_RUST=~/.cache/claude/rust-win scripts/check-windows.sh [build|test]` (rustup-Toolchain
  mit `x86_64-pc-windows-gnu` in `~/.cache/claude/rust-win`, Tests unter Wine in eigenem Prefix ohne Audiotreiber).
  Die App lässt sich nur auf `windows-latest` bauen (Qt für MSVC).
- Nächste Schritte: siehe oben „Offen daraus“ (Win2 zuerst). Die Maschine `win` in libvirt ist noch nicht
  angefasst (aus, kein Snapshot).

Offen sonst:
- Am Scarlett: Gain von Eingang 2 zurück (Aufnahme 9.11.: 1957 Samples in 10 s auf Vollaussteuerung);
  Direktmonitor aus, wenn „Bass hören“ an ist. J-A5 Schritt 6 und J-F3 Schritt 3 am Gerät spielen.
- L11 (Shuffle aus importierten Dateien) ist eine Entwurfsfrage: Swing nur in der Zeit oder auch im Notenbild.
- Mehrere Worktrees dürfen sich kein `CARGO_TARGET_DIR` teilen, wenn sie gleichzeitig bauen (10.11.: veraltete
  Artefakte, „cannot find function“).
- PR-Agent scheiterte in dieser Nacht in jeder Runde („Failed to review PR“, je etwa 14 Minuten); alle Reviews
  kamen vom neuen Claude-Agenten.

## Übergabe (09.11.2026, Harmonicon)

#226 (alle offenen Harmonicon-Punkte) und Kante 1.76 (#129) in `main`; `pub` aus #226 freigegeben. Branch
`harmonicon-reste`: Kleinigkeiten aus den Reviews, W9, L3, W3, E5, dazu Kante 1.76.1 (`KanteSongMap`). Was danach
offen bleibt, steht in der ROADMAP unter „Nach #226“.

## Übergabe (09.11.2026)

`main` mit #219 (Review-Reste), #221 (Kante 1.75.1), #222 (Quiz-Übersicht je Saite und Bund, L4 Teil 2), #223
(Intervalle im Gehörtraining gewichtet, L4 fertig), #224 (verstimmte Saite, L6). Gitea-CLI heißt jetzt `gt`.

Offen:
- #220 (`tea` → `gt` in `scripts/gitea/`, `cloud-setup.sh`, `agent.md`): Review ohne Wichtig; braucht die Bestätigung
  des Eigentümers (ändert `agent.md`). Bis dahin liegen die Skripte in `~/.cache/claude/kontra-wt/gt-cli`.
- Erlaubnis-Regel für Merges in den Claude-Code-Einstellungen nennt noch `tea pr merge`; Eigentümer stellt auf `gt` um.
- In Runde 23 freigegeben: `quiz::Heat`, `Quiz::heat`, `FretRange::places`, `QuizStats::counts` (#222);
  `EarQuiz::stats`, `EarQuiz::new`/`next`/`answer` mit `now_s`, `QuizStats::{record_interval, interval_weight,
  with_places_of, with_intervals_of}` (#223); `kontra_session::DetunedString`, `Summary::detuned`, `summary::detuned`
  (#224).
- `intonation_parts` nennt gleichnamige Saiten (Drop D) ohne Oktave (Bestand aus #224).

## Übergabe (30.10.2026, Branch `device-clock`, PR #209, ersetzt #186)

R3 erster Teil: Gerätestempel über eine DLL (`engine/src/device_clock.rs`), Verluste unter 4 ms zählen nicht, Sperre
am Wiedereinsatz nur nach echtem Verlust mit klingender Saite, 10 ms, im Onset-Detektor (Eigentümer, Runde 17,
Option 1). Neuer PR statt #186. Neue `pub`: `OnsetDetector::mute`, `NoteTracker::mute_onsets` (kontra-dsp); aus #186
`Event::{Stalled, Resumed}`, `Session::on_stalled`, `Session::on_resumed`, `PracticeEvent::{InputStalled,
InputResumed}`. Offen: Prüfung am Solo (Aussetzer erzwingen, Latenz und Xruns).

## Übergabe (30.10.2026, Runde 17)

Runde 17 beantwortet (ROADMAP, „Entscheidungen Runde 17“): Doppelgriffe über Mikrofon aus (Branch `runde-17`),
Meldezeit 70 ms je Note außer Tönen unter E1. Einmessung der Techniken je Bass (LH-BEW-17) zurückgestellt, Slap
und Pop über Kabel bis dahin nur Hinweis (Branch `tech-hint`). #198 (Brummen,
ohne Drift-Regel) und `device-clock` (PR #209, ersetzt #186) laufen in eigenen Branches. Nächste Sitzung:
Hardware-Prüfung mit dem Eigentümer, geführt. Nächster Schwerpunkt offen; der Eigentümer wird zu R5 (pYIN) erneut gefragt.

## Übergabe (29.10.2026, E8 Brummen)

PR `hum` (E8): Brummen wird vor der Erkennung abgezogen, F3-Regel bleibt als zweite Linie. Neue öffentliche
Schnittstelle zur Freigabe: `KorpusSet::HumLine` (Satz `hum-line`). Geändert: `DetectedNote::stands_out` ist für tote
Noten (`Muted`) falsch. Offen: Abzug unter langem Spiel ohne Pause (> 8 s), schnelle Drift nach einer Note (Kleinigkeit, Runde 17), Stimmgerät nutzt noch die Kerbfilter.

## Übergabe (29.10.2026, Harmonicon-Analyse)

Harmonicon untersucht, 39 Vorschläge gewählt (ROADMAP, „Entscheidungen Harmonicon-Analyse“; Lastenheft ergänzt).
Zuerst F1 und F2 (Fehler, je ein PR mit rotem Test), dann nach Wert und Aufwand: A1, A2, L5 (Auswertung), E3, A5, E1,
E2, W2, W5. W2, W4, W6, W7 brauchen beim PR die Bestätigung des Eigentümers in Worten.

## Übergabe (28.10.2026, nach Runde 16)

`main` mit #169–#175: Runde 16 umgesetzt (Kante 1.49 und 1.50, Probenzeichen, Pop in Dreiklängen, Zwischenspeicher,
Pegel in der Notenansicht, Wayland-Regel). QA-Runde 28.10. (J-B5, J-F1) in der ROADMAP, B1 behoben (#175).

Offen:
- Kontra #176 (B2, B3, B5, B7, B9): auf Kante 1.51 umgestellt (`DrawerSkin`, `FocusTrap` entfallen),
  wartet auf Review und Merge.
- Trenner der Seitenleiste für Screenreader stumm schalten: in Kante (`KanteScope.popup`), nicht lokal.
- Danach Hell/Dunkel (M20) als Kante-PR mit Einstellung in Kontra; B8 (niedrig).
- Extreme Vergrößerung und kleine Auflösungen getrennt anschauen: Screenshots je Seite, Ideen, Entscheidung mit dem
  Eigentümer (ROADMAP, QA-Runde 28.10.; enthält B6 vor dem Abspielen).
- pub aus #172, #174, #176 und Kante 1.50 in Runde 17 freigegeben (Liste unten).
- Kleinigkeiten: `pressByKey` ohne `toggle` (Qt < 6.8); Hinweis „Paket geöffnet“ (#164); Paketgröße ohne Test;
  MusicXML `<degree>`/`<offset>`; `staffSpace` ohne Untergrenze (#171); Werkstatt- und Warten-Zeilen in niedrigen
  Fenstern (#175).
- Bruch (#174): vor dem 28.10. erzeugte Stücke tragen Akkorde als MIDI-Marker; neu erzeugen.

## Übergabe (28.10.2026, nach Runde 15)

Keine offenen Kontra-PRs; `main` mit #151–#165. Runde 16 steht im Entscheidungs-Artefakt (Dokument
`antworten/runde-16`).

Offen:
- Kante #86 (1.49: Return auf Knöpfen, `KanteFocusFollow`, `KanteStyle.scheme`, `KanteSteps.skipped`,
  `axisTitle`, Rahmen um falsche Töne): drei Review-Runden, offen ein Wichtig (`scheme` schaltet auch Kante Light
  dunkel). Angehalten nach der Review-Regel; Runde 16 fragt, ob `scheme` herausgenommen wird, und bestätigt das
  Release 1.49.
- Nach Kante 1.49: Kante in Kontra übernehmen (`scripts/sync-kante.sh`), `KanteFocusFollow` auf langen Seiten,
  `skipped` für die übersprungene Latenz in der Einrichtung, Histogramm-`axisTitle` übersetzen; Hell/Dunkel als
  Einstellung mit Schalter im Präsentationsmodus (M20); dann J-F1 und J-B5 erneut spielen.
- Kleinigkeiten aus den Reviews, nicht behoben: `.part`-Reste im Backing-Cache bei Abbruch (#162); Hinweis
  „Paket geöffnet“ nennt Zieltempo und „Fortschritt bei null“ auch, wenn nichts übernommen wurde (#164);
  Grenzen der Paketgröße ohne Test (#164); MusicXML `<degree>` und negativer `<offset>` (#156).
- Offene Befunde mittel: S12, J10 (Teilnamen, Kante-Baustein), J11 (Glossar ohne Bilder/Hörbeispiele).
- Zur Freigabe in Runde 16 gelistet: die neuen pub-Schnittstellen aus #152–#164 und Kante 1.49.

## Übergabe (28.10.2026, QA-Nacht)

QA-Runde 27.10. mit allen Personas (ROADMAP). Die Korrekturen der Nacht sind als #137–#143 und #145–#150 gemerged,
dieser Bericht als #144 zuletzt.

Runde 15 steht im Entscheidungs-Artefakt (Einrichtung, Übungsseite, „Lage“, Instrument, `.kontra`, Kante Light,
Kante-Bausteine, Demo-Modus, Kurs aus Ordner, QA-Schalter, pub, Reihenfolge). Nach den Antworten: Lastenheft und
ROADMAP-Abschnitt „Entscheidungen Runde 15“.

Offene Befunde mittel (ROADMAP, QA-Runde 27.10.): M4, M5, M6, M9, S3, S12, J2, J3, J10.
Offen in Kante (J-F1 hängt daran): S1-Rest (Return löst `KanteButton` nicht aus), S2 (Scrollen zum Fokus), S6 (Deuteranopie).
In `pocket-band` (unten) liegt weiter das Ziel-Band; Kante-Stand der Kopie 1.40, Kante `main` 1.48.

## Übergabe (25.10.2026, abends)

Keine offenen Kontra-PRs. `main` = #135. Kante #77 (1.41 Ziel-Band im Histogramm) wartet auf den Eigentümer;
danach Kontra-Branch `pocket-band` (Worktree `~/.cache/claude/kontra-wt/band`, Target `kontra-band-target`; sonst
keine Worktrees).

Nächste Schritte (Runde 14, `next`: courses):
1. Kurswerkstatt mit Fenster (LH-LRN-15, J-G6, Ziel 1.0): Kurs anlegen, prüfen, packen in der App statt
   `kontra-cli course new|check|pack`. Personas P4 (baut Kurse), P2.
2. Danach die Hardware-Prüfungen (geführte Sitzung mit Bass und Scarlett Solo, siehe „Offen“ unten).
3. In der nächsten Entscheidungsrunde (15) zur Freigabe listen: `CourseStore::add(path, cache)`,
   `CourseStore::subtitles(id, src, cache)`, `PackError::Newer`, `CoursePack::open`,
   `lesson::read_media(path, src)` (vorher Bytes); `Learning::term_texts` filtert jetzt nach Profil.

Eigentümer im Chat (25.10.): „merge alles wenn die runden durch sind“ galt für #131, #134, #135 (erledigt)
und bestätigte deren CI- und packaging-Änderungen; keine Freigabe für spätere PRs.

Bewusst offen gelassen (Review #134/#135, beantwortet):
- Fehler beim Lesen eines Kurses nennt in der App den Pfad nicht (Nutzer hat die Datei eben gewählt).
- Bestand #133: nach einem Xrun füllt der stumme Ausgang sofort einen zweiten Block (Vorfüllen; kein Überschuss).
- Nebenbefund: Tests hinterlassen `kontra-core-*`-Ordner im `TMPDIR` (Core-Tests ohne Aufräumen).

Kurse (LH-LRN-14) gemerged: #131 Format und `kontra-cli course` (Zip über die Crate `zip`), #134 Kurse in der App
(Datei, https-Adresse, Update mit `revision`, Entfernen, Glossar über alle Kurse, Video mit Untertiteln, WebM und
MP4, Dateityp `application/x-kontrakurs`, Qt Multimedia in der CI), #135 Glossar nach Instrument, Kurse von der
Datei statt im Speicher. #133 Null-Ausgang-Test unter Last.

Lernen (Runde 13, `LERNEN.md`): Kapitel 1–15, Glossar, „?“ an Fachbegriffen und Legende an Zeichen (#118–#130)
gemerged. Offen: Kurswerkstatt mit Fenster (LH-LRN-15, für 1.0). Kursfassung `revision` im Manifest: Das Update sagt
neuer, gleich oder älter. Runde 14 beantwortet (ROADMAP): danach zuerst Kurse fertig, dann Hardware-Prüfungen.

Neue pub-Schnittstellen, in Runde 14 freigegeben: `kontra_content::lesson` (`Lessons`, Blocktypen, `scopes`),
`kontra_session::{Learning, LearnState, LearnStore, UnitState, place, positions}`, `EarQuiz::fixed`, Core
`learn_json`, `lesson_json`, `lesson_seen`, `lesson_ear`, `term_ear`, `lesson_exercise`, `finale_exercise`,
`glossary_json`, `glossary_list_json`; `kurspaket`: `lesson::{CoursePack, CourseManifest, PackError, Author,
new_course, pack, COURSE_*}`, `Block::Video::subtitles`, `pub(crate) Zip::{read_text, size}`, CLI `CourseArgs`, `CourseCommand`, `course::run`. `kurs-adresse`: `CourseStore`, `CourseFetch`,
`CourseError`, `Learning::{with_courses, courses, term_sources, term_texts}`, `Http::download`, `lesson::{read_media,
cues, Cue}`, `MAX_COURSE_BYTES`, `Settings::course`, Core `course_preview`, `course_add`, `course_remove`,
`course_fetch`, `course_fetch_poll`, `choose_course`, `lesson_video`, `is_course`, `fake_course_web`,
`set_course_http`; Brücke `coursePreview`, `courseAdd`, `courseRemove`, `courseFetch`, `chooseCourse`,
`lessonVideo`, `startCourse`, `courseFetchJson`. In Runde 23 freigegeben: siehe Übergabe oben.

Plan (Eigentümer, 24.10.): Didaktik I4 (#106), I5 (#107), I6 umgesetzt. Offen aus
I5: Ziel-Band im Histogramm (Kante). I6 Phrasengrenzen aus Zögern: #128.

CI läuft seit 24.10. auf GitHub (`.github/workflows/ci.yml`, Status `github / test` an Gitea, #102; seit
10.11. mit den Windows-Jobs); Gitea führt nur
PR-Agent aus.

Gemerged seit 14.10.: #90–#97 (STAND, Tests, Dateidialoge, Review-Regel), #98 (Kante 1.35–1.39, G9), #99 (I1 Ohne
Hilfe prüfen; dabei: später letzter Ton im Loop zählt für seinen Durchgang, gespeichertes Tempo = gespieltes), #100
(Stück-Generator, Stufe 9), #101 (Beat-Erkennung 12,8 ms zu früh, Abnahme LH-BIB-06), #102 (CI auf GitHub), #103
(CI-Meldung wiederholen), #104 (flakige Treiber-Tests), #105, #106 (I4 erst der Puls), #107 (I5 Lage-Ziel), #108
(I6 Bausteine), #109 (Vorzähler: Klicks 2–4 fehlten nach gesetztem Tempo), #110 (ProgressPage `data` umbenannt), #111
(Stück-Generator: Schwierigkeit), #112, #113 (Kante 1.40), #114 (Generator: nur Timing), #115 (Bausteine nach Phrasen).

## Offen

- **Flakiger Journey-Test** J-C5 (`c5_techniques.rs`): vermutete Ursache (nicht nachgestellt): die Analyse lag
  unter Last mehr als 250 ms hinter der Uhr; die Session wartet jetzt auf sie (`Event::Heard`, #132). Tritt er
  wieder auf, ist es eine andere Ursache.
- **Speicherdialoge:** seit #92 über das Desktop-Portal; Vorschlag (`selectedFile`) und Titel im echten KDE-Dialog
  ungeprüft (Paket, Bericht, Daten).

- **Dauertest ohne Last** (Runde 12): in der nächsten Nacht allein, nach allen Builds, auf dem Solo; jetzt über den
  PipeWire-Host (#73) mit Puffer 128 und Echtzeit-Priorität. Vorher 55 Xruns in 60 min (Puffer 1024, Builds nebenher).
- **Scarlett-Eingang** ist wieder ein PipeWire-Knoten (24.10., Quelle und Senke). Offen: am Gerät prüfen, dass
  Latenz und Pegel stimmen (H1, H8).
- **Offen aus der Hardware-Prüfung:** H5 Ausklingen der leeren Saite als Extra (zählt nicht mehr in Quoten), H6
  Slap/Pop (Aufnahmen weiterer Spieler), Echtzeit-Priorität ohne `realtime`-Gruppe (rtkit nur über MPL-Crate).
- **Songsterr-Suche** (#71/#73): undokumentierte API; ändert Songsterr sie, sagt Kontra „unlesbar“. Flatpak hat jetzt
  `--share=network`, `--filesystem=xdg-download:ro`, `xdg-run/pipewire-0` (Flathub-Prüfung beachten).
- **Flow-Tests im echten Fenster:** `scripts/qa-session.sh --input-file <Datei> --run '<xdotool …; import -window
  "$KONTRA_QA_WINDOW" shot.png>' -- -qwindowgeometry 1280x800+0+0 …` (bei `QT_SCALE_FACTOR` logische Größe),
  `QT_FORCE_STDERR_LOGGING=1`, `--focus-log`; Fenster erst nach etwa 5 s zeichnen lassen, sonst ist das Bild schwarz.
- **Flageoletts** (#51): Bewertung oktavtolerant; künstliche ohne eigenes Zeichen in Kante. GP4-Arten 15/17 mit echter
  GP4-Datei gegenprüfen; MusicXML-Naturflageolett ohne Saite/Bund bleibt beim gegriffenen Ton.
- **Zweiter Leser 13.10.** (#50–#54): Befunde und Antworten in den PRs; offen: `heard()`-Testkopie (#50),
  Einschwingen der Brummfilter (~0,6 s ab Start des Eingangs, der mit dem Lauf startet; der Einzähler deckt es, ohne
  Einzähler die ersten Töne) am Gerät prüfen.
- **Stem-Trennung** (LH-BIB-09): mit echtem Demucs gespielt und gemessen (QA-Runde 14.10., PR demucs-gui); im Flatpak
  ausgegraut; Regler „Original-Bass“ im Mixer (#76), am Gerät noch nicht gehört.
- **MIDI-Auswahl** (LH-EIN-12): mit zwei echten Keyboards nicht geprüft.
- **Hardware-Prüfungen vor 0.1**, noch offen: Klang, Transponieren mit Bandaufnahme, echtes MIDI-Keyboard, Mikrofon
  mit Lautsprechern (J-E2), Soak ohne Last, Mithör-Latenz (nach #58), Tastatur/Screenreader am Gerät.
- **Profilwahl „Keyboard“** erst mit den Tasteninstrumenten nach 1.0.

## pub-Schnittstellen, in Runde 23 freigegeben

- Audit 14.11.: QML `Main.openPiece` (#351); `kontra_model::{read_note, ReadNote}` (#354);
  `KorpusSet::{requirement_misses, IDLE_MAX_PER_MINUTE}` (#356).
- #48/#49: `Core::home_json`, `Core::loaded_title`, `Library::plain_paths`, `TrackInfo::is_percussion`.
- #50: `TechniqueTarget`, `technique_signs`, `TechniqueResult::sign`, `Annotation::slide_cents`.
- Runde 12 und danach (freigegeben in Runde 12 bis #66; neu): `startup_language`, `Settings::piece_mode`,
  `Library::find_moved`, `DeviceInfo::past_pipewire`, `audio_priority`/`Priority`, `Http`/`Web`/`FileHttp`.
- #63/#66: `Calibration::beat_at`, `LiveCalibration::beat`, `LiveTuner::input_block`, `Core::calibration_beat`,
  `Core::setlist_add`; QA-Schalter `--screenshot-notes`, `--focus-log`.
- #58: `Calibration::count_in`, `calibration::COUNT_IN`, `CheckTake::player_offset_ms`. #60: `PitchRevision`,
  `Event::Pitch`, `revise_pitch`, `NoteTracker::pitch_revised`, `Session::on_pitch_revision`.
- #76: `BackingAudio::{stereo, with_bass}` (jetzt ein Typ statt `Arc<Vec<f32>>`), `Gains::bass`,
  `BackingTrack::with_bass_of`, `LiveSetup::original`, `Settings::bass_volume`.
- demucs-gui: `Core::forget_stems`, `Core::qa_separator`, `store::cache_dir`, `BassRemoval::{size, remove, usage}`,
  `StemJob::remaining`, `SeparationJob::remaining`.
- blind-probe (I1): `Mode::Probe`, `Run::spread_ms`, `Session::played_speed`, `Core::{start_probe, is_probing, bars_at}`,
  `pub(crate) Matcher::has_pitch`; Brücke: Invokables `startProbe`, `loopAt`, Properties `probing`, `autoprobe`;
  `AppArgs::probe` (QA-Schalter `--probe`).
- chaining (I6): `Chain` (`new`, `step`, `index`, `count`, `is_last`, `on_pass`), `ChainOrder`,
  `Core::{start_chain, stop_chain, chain_json}`, `UiEvent::ChainStep`; Brücke: Property `chainJson`, Invokable
  `startChain`.
- laid-back (I5): `Pocket` (`key`, `from_key`, `band_ms`, `judge`), `PocketVerdict`, `Settings::pocket`;
  Brücke: Property `pocket`, Invokable `changePocket`.
- #106 (I4): `Judging`, `Arrangement::judging`, `ExpectedNote::any_pitch`, `ExerciseSpec::judging`,
  `pub(crate) TIMING_TEXT`.
- phrase-blocks: `Blocks` (`Bars`, `Phrases`); `Chain::new(a, bars, blocks, order, w)`, `Core::start_chain(blocks, order)`;
  Brücke `startChain(blocks, order)` mit "off" | "2" | "4" | "phrases". #114: `exercise::Description::judging`.
- #111: `exercise::Level` (`ALL`, `key`, `from_key`, `Default`); `ExerciseKind::Song(Style, Level)`.
- #100: `exercise::Style` (`ALL`, `key`, `from_key`, `minor`), `ExerciseKind::Song`.
- #52: `Yin::estimate_attack`. #54: `evaluate_laptop_jack` (ersetzt `simulate_laptop_jack`). #56: `Rhythm::Ghost`.
- Runde 17 (`runde-17`): `ChordHearing::OneTone`, `Summary::untold_double_stops`.
- Kleinigkeiten nach R1/R8: `SessionEvent::Reopened` (Note nach einer Rücknahme wieder offen).
- `cleanup` (LH-NF-15): `ReportLimits` (`met`), `KorpusSet::report_limits`,
  `Evaluation::{p95_report_from_e1_ms, p95_report_below_e1_ms}`, `korpus::report::E1_MIDI` (`pub(super)`).

- `tech-hint` (Runde 17, Slap/Pop als Hinweis): `TechniqueGrade` (`Judged`, `Hint`), `TechniqueResult::{grade, mark}`,
  `Summary::hint_techniques`; `pub(crate) TechniqueJudge::hints`.
- `shuffle-glyphs` (L11, W11): `kontra_model::Feel` (`Straight`, `Shuffle`), `Arrangement::feel`,
  `Accent::Offbeat` (kontra-engine); `pub(crate) SHUFFLE_TEXT`, `Score::feel` (kontra-content).
- `input-state` (E3, LH-EIN-15, #213): `InputState` (`key`), `Core::{input_state, input_detail, retry_input,
  is_tuning}`, `AudioError::is_denied`, `EngineError::is_denied`, `LiveError` (`Input`, `Setup`; `Live::start`
  gibt ihn statt `EngineError`), `Live::reopen`, `Practice::replace_output`, `kontra_session::EngineError`
  (Re-Export); `pub(crate)`: `InputStatus`, `InputUse`, `Unstarted`, `Core::{input_opened, device_lost}`, `lost_side`, `InputUse::Ear`, `InputStatus::{remember, opened_input}`, `Core::input_lost_in` (ersetzt `input_lost`), `unplug::Lost::id` (`Core::live_setup` privat); Brücke:
  Properties `inputState`, `inputDetail`, Invokable `retryInput`. `Event::Error`, `PracticeEvent::Error` und `UiEvent::DeviceLost` tragen jetzt die Seite (`Direction`) und den rohen Grund.

- `fret-quiz` (L4, LH-LRN-18): Modul `quiz_stats` (`FILE`, `FretRange` mit `low`, `high`, `new`, `QuizStats` mit
  `range`, `new`), `Question::fret`, `Quiz::stats`; geändert: `Quiz::new(kind, instrument, stats, seed, now_s)`,
  `Quiz::next(instrument, now_s)`, `Quiz::answer(midi, instrument, now_s)`, `Core::quiz_start(kind, low, high)`;
  `Quiz::lost`, `data::Bundle::quiz`; `pub(crate)`: `Outcome`, `QuizStats::{record, weight, merged}`,
  `FretRange::frets`; Brücke: `quizStart(kind, low, high)`,
  `quizJson` mit `range` (auch vor dem Start).
- `noise-floor` (E6, LH-EIN-16): `gate_over_floor`, `OnsetDetector::{measure_floor, noise_floor_db, set_gate}`,
  `NoteTracker::{measure_floor, noise_floor_db, set_onset_gate}` (kontra-dsp); `Event::NoiseFloor`,
  `Input::{measure_floor, set_onset_gate}` (kontra-engine); `LiveSetup::onset_gate_db`, `LiveCalibration::onset_gate_db`;
  `Settings::onset_gate_db`.

## pub-Schnittstellen, in Runde 17 freigegeben

- F3: `DetectedNote::{is_pitchless, stands_out, over_background}`, `Evaluation::pitched`; `pub(crate) yin::power_at`.
- A2: `Summary::recalibrate`, `Summary::{before_beat_hits, after_beat_hits}`.
- R4 (loopback-cal): `LiveLoopback` (`start`, `poll`), `LoopbackResult` (`from_trip`), `LatencyFrom`,
  `Settings::{latency_from, loopback_ms, click_ms}`, `Core::{start_loopback, lean_ms, latency_note}`,
  `pub(crate) Core::{poll_calibration, latency_hint, check_audio_path, audio_path}`, `pub(crate) forget_on_switch`,
  `AudioPath`, `Settings::measured_on`; Brücke: Invokable `startLoopback`, Properties
  `cableMeasuring`, `latencyNote`. `CalibrationResult::Measured::latency_ms` kann jetzt negativ sein.
- R2: `ExpectedStrike` (`new`, `with`, `tones`, `MAX_TONES`), `ExpectedTone`, `NoteTracker::{expect, forget_expected}`,
  `Input::{expect, forget_expected}`, `Expecting`, `evaluate_expecting` (Session: `evaluate_korpus_expecting`),
  `Evaluation::{first_pitch_correct, turned_wrong, shifted_first, shifted_final, report_ms}`;
  `pub(crate)`: `Yin::estimate_expected`, `Session::{input_s, expected}`, `Practice::take_told`, `Told`.
- R7: `StringVerdict`, `StringHeard`, `Unclear`, `Instrument::string_log_b`, `InharmonicityMeter` (`new`, `window`,
  `measure`), `Stiffness`, `StringModel` (`for_instrument`, `with_log_b`, `fret`, `pick`), `Pick`, `FROM_PEAK_S`,
  `WINDOW_S`, `LOG_B_PER_FRET`, `TrackerConfig::strings`, `NoteTracker::string_verdicts`, `Event::String`,
  `tell_strings`/`StringTold` (Session: `tell_korpus_strings`, `read_korpus_strings`), `Session::{on_string,
  strings_heard}` (Einsatz, Durchgang, Note, Urteil), `Summary::strings`, `StringTally` (`of`); `pub(super)`
  `Expectations::near`, `forget_string`. Zurückgenommene Noten bekommen kein Urteil; Urteile überleben das Neuwerten.
- R1: `NoteRetraction`, `NoteTracker::{retracted, told}`, `Event::Retracted`, `kontra_engine::retract`,
  `Session::on_retraction`, `Evaluation::retracted`; `pub(crate)`: `Yin::estimate_short`, `ShortEstimate`,
  `Matcher::release`.
- R8: `DoubleStopVerdict`, `DoubleStopHeard`, `ChordHearing`, `InputSource::chord_hearing`,
  `NoteTracker::double_stops`, `Event::DoubleStop`, `Session::on_double_stop`; Korpus: `generate_double_stops`,
  `announce_second_tone`, `double_stop_mixtures`, `evaluate_double_stops`, `DoubleStopSet`, `DoubleStopStrike`,
  `DoubleStopPlayed`, `DoubleStopTally` (`add`, `detected`, `false_alarms`), `DOUBLE_STOP_INTERVALS` (Session
  reicht sie durch, ohne `DoubleStopPlayed`); `pub(crate)`: `dyad::{DyadCheck, Heard, FRAME_S, SKIP_S}`.
- #172: `CacheEntry`, `BackingCache::{entries, forget, clear}`, `BassRemoval::{entries, forget, clear}`,
  `Core::{caches_json, forget_cached, clear_cache}`. #174: `song::parts`, `CHORD_TEXT`, `BarHead.markers`.
  #176 (QML): `SummarySheet.returnTo`, `.behind`, `GlossaryReturn`. Kante 1.50: `KanteRehearsalMark`,
  `KanteStyle.partText`, `rehearsalText`.

## Für den Eigentümer

- LH-NF-15 (Meldezeit): in Runde 17 entschieden, 70 ms je Note außer Tönen unter E1 (gemessen; heute 69 und 80 ms).
  Seit `cleanup` je Note geprüft: verfehlt `line-5` ab E1 74,7 ms und `hum-line` 72,0 ms (Ausnahme mit gemessenem
  Wert, zu entscheiden: nacharbeiten oder bestätigen); unter E1 94,7 ms.
  Am echten Bass offen (Hardware-Prüfung): Fingertipp vor dem Anschlag wird zurückgenommen (etwa 5 min).

- #131 (Kurspakete): drei Review-Runden mit offenem Wichtig (pub-Liste, Zip-Bombe über Deflate, dann über STORED).
  Nach der Review-Regel angehalten; Vorschlag im PR (eigene Zip-Lesung behalten, Größen zentral erzwungen). Merge
  erst nach deiner Entscheidung; die Folgearbeit (Kurse in der App) wartet darauf.

- Merge-Erlaubnis als Regel in den Claude-Code-Einstellungen eintragen (Runde 11).
- Entscheidungs-Artefakt: https://claude.ai/artifact/EsQvZ5epqB3WeBgFEhytpN
