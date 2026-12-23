# Forschung zur Audio-Engine: Messberichte (29.10.2026)

Je Punkt ein Prototyp, gemessen vorher/nachher auf denselben Daten. Zusammenfassungen der Berichte; die Prototyp-Branches `exp-*` blieben lokal. Ergebnisse der Umsetzung: Abschnitt „Ergebnisse“; Plan: Issues auf Gitea.

## pitch-fast (Punkte 1, 2), 29.10.2026 — Zusammenfassung
Prototyp: Branch exp-pitch-fast (nur lokal), Env-Schalter KX_*, Rohdaten out/, outw/.

Punkt 1 wachsendes YIN-Fenster (L=1,06 + Bestätigung, volle Schätzung revidiert beide Richtungen):
IDMT p50 78,9 → 61,0 ms (E2–D#3 79 → 52), korpus check p95 line-4 81 → 69, line-5 100 → 80 ms.
Endgenauigkeit gleich (91,6 → 91,3 %), erste Meldung 1–2,5 Punkte öfter falsch, FiloBass kein Gewinn,
nsynth Präzision 99,4 → 95,7 % (Vorläufer/Zweitburst), fretless-5 Cent-Grenze FAILED, 4 Tests rot.
Nötig: estimate_short ohne Allokation, Revision nach unten + nur Cent, Ereignis „Note zurückgenommen“,
vorläufiges Urteil in der Session. Aufwand M. Unbewiesen: Fingertipp-Vorläufer am Bass des Eigentümers (~5 min).

Punkt 2 erwartete Note: Gewinn zum großen Teil Bias. Locker: IDMT 95 % aber falsche Treffer bei +1 von
16 auf 47 (FiloBass −1: 53 → 97). Mit Bestätigung durch das volle Fenster: Endurteil unverändert (keine
zusätzlichen falschen Treffer), erste Meldung IDMT +3,2, FiloBass +8,3 Punkte; kaum schneller (58 vs 61 ms).
Nur als Torwächter der ersten Meldung, nie als Entscheider. Aufwand M–L (Tab-Zeit → Sample-Zeit, hängt an 3).
Toleranzen auf denselben Daten gewählt; echte Spielfehler unbewiesen.

## timing (Punkte 3, 4), 29.10.2026 — Zusammenfassung
Prototyp: Branch exp-timing (1042985, nur lokal). Simulation sim3.py/sim3.out, Lean-Versuch exp_lean.rs, lean.out.

Punkt 3 Gerätestempel + DLL: bringt etwas. Heute exakt bei festem Quantum mit Echtzeit (p95 0,08 ms);
ohne Echtzeit unter Last nur 70 % ≤5 ms; Quantum 128→1024 zwischen Kalibrierung und Lauf 37 ms Fehler
(passt zur Messung 14.10.); zwei Geräte ±50 ppm nach 5 min p95 24 ms. DLL: überall ≤0,12 ms, sofern
capture-Semantik (erster Frame) stimmt; sonst 1 Quantum daneben. cpal: PipeWire capture = now−delay
(CLOCK_MONOTONIC, delay ohne queued/buffered); ALSA htstamp ab Prepare je Stream; Abbildung über Stream::now().
Offen: Loopback am Solo (~15 min, 10×check loopback, mit/ohne RT, force-quantum 1024). Aufwand M.

Punkt 4 Klick-Kalibrierung schluckt Lean: bringt klar. Mit echtem Code: Fehler = −Lean (bzw. Latenz bei
max(0)). 15 ms Früh-Spieler gilt bei Ziel „Auf den Punkt“ in 83–99 % als gehalten. LH-EIN-14 kommt bei
echtem Lean nie, ohne Fehler in 25–36 % (σ10) wegen ±4 ms Median-Fehler aus 8 Klicks; Begleitung vs.
nackter Klick → Schleife „zu spät“. Mit Loopback: richtig, aber LH-EIN-14 rät dann bei echtem Lean
falsch → LH-EIN-14/LH-BEW-09 mit umbauen. Nebenbefund ON_TIME_MS 10 → Lean ±10 ms nur 10 % erkannt.
Aufwand S–M. Eigentümer ~10 min: loopback R, 3× calibrate K, Lean = K−R, ein Lied mit K und R.

## pyin (Punkt 5), 29.10.2026 — Zusammenfassung
Prototyp: Branch exp-pyin (nur lokal) (cca9f60, Basis ba3bdb5 vor #193). Env-Schalter KONTRA_PYIN*, KONTRA_BASE_GATE.

Urteil: bringt nichts. Gleiche Meldezeit: IDMT 91,6 → 89,9–90,5 %, mehr Halbtonfehler (19 → 30–35),
FiloBass gleich/schlechter, idle-line 41 → 48/min. Thump-Regel nicht ersetzbar.
Held-out (Dateien geteilt): Vorteil nur durch Warten; main mit Konfidenz ≥0,9 für die Übereinstimmung
ist gleich gut (FiloBass 66,9 → 72,3 %, Median-Meldezeit +~35 ms).
Voicing bringt keine neue Information (hängt an derselben CMNDF-Mulde); trennt Dead Notes schlechter.
Nebenbefund für 1/2: adaptiv früh melden bei klarer Mulde, sonst warten; erwartete Note könnte das Warten verkürzen.
idle-room: 26 tonlose Falschnoten sind ein Onset-Problem (vor #193 gemessen).

## techstring (Punkte 6, 7), 29.10.2026 — Zusammenfassung
Prototyp: Branch exp-techstring (8763ca4, nur lokal): Konverter idmt-sb, KONTRA_STRIKE_LOG.
Daten: IDMT-SMT-Bass 1,58 GB in testdata/korpus/local/dl/idmt-sb (gitignored). Achtung: conv/idmt-st ist
veraltet (ohne Technik-Feld), `korpus techniques` darauf zählt alles als plain.

Punkt 6: Schwellen stabil über Dateien (LOFO kaum Abfall), aber an den einen Bass angepasst: auf SB
(3 Bässe) Slap 42 %, Pop 15 % Recall (ST in-sample 80/66). Vibrato 15,6 % als Muted. Abeßer-Merkmale +
logistische Regression: mit Training über mehrere Bässe Slap/Pop stark besser (z. B. Pop 12→75 %),
aber Plain-Fehlalarme bis 26 %. Ein Bass trägt kein Modell. Sofort (S): Konverter + SB als 2. Satz,
Schwellen auf ST+SB. Echt (M–L): eigene Aufnahmen mehrerer Bässe/Spieler.

Punkt 7: Saitenerkennung über Inharmonizität (log10 B = a_Saite + Bund·log10(2)/6), held-out je Bass:
93,8 % (Zufall 41,5 %, tiefster Bund 44,2 %); IDMT-ST-Linien 76 % (>0,5 s Noten 90 %, <0,2 s 60 %);
Palm-Mute ≈ Zufall. Urteil ~280 ms nach Anschlag. Risiko: andere Mensur/Saiten/5-Saiter verschieben
a_Saite. Aufwand M, Kandidaten aus der erwarteten Note.

## dyadstretch (Punkte 8, 9), 29.10.2026 — Zusammenfassung
Prototyp: Branch exp-dyadstretch (1fdf151, nur lokal), Code in crates/exp.

Punkt 8 Doppelgriffe: heute bei Doppelgriff 21–54 % falscher Ton, nie „zwei Töne“. Klapuri 2006
informiert (Tab gibt beide Töne vor), ohne Oktaven: IDMT-Mischungen 95 % erkannt, Fehlalarm 2,1 %;
NSynth 87 % / 0,4 %; synthetischer Korpus 0 Fehlalarme. Oktaven 0 %. Blind 45 % / 5,7 %: bringt nichts.
Urteil ~160 ms nach Anschlag, 0,43 ms je Einsatz. Aufwand M (erwarteter Doppelgriff von der Session).
Unbewiesen: echte Doppelgriffe (Eigentümer ~15 min Aufnahmen).

Punkt 9 Stretch: Bandteilung bringt nichts (Fine-Latenz oder verwaschene Anschläge). Nebenbefund:
`lead` win/2 → win/16 spart 37 ms (Standard 133→96) bzw. 75 ms (Fine 267→192), Messwerte gleich,
Tests grün; Aufwand S. Doku-Fehler: Fine kostet 133 ms mehr, nicht 85. B0 bei 50 %: Standard 6,8 dB
Wackeln, Fine 0,5 dB. Hörtest: wav/ (b0-synth, b0-nsynth, e1-idmt, plucks-synth, kicks, line-idmt), ~10 min.

## Notenende (E5, LH-BEW-10), 09.11.2026

`crates/dsp/src/tracker/ends.rs`: Der Tracker folgt jeder Note ab 60 ms nach dem Anschlag. Pegel = Spitze über eine
Periode des tiefsten Tons (27 ms am Viersaiter, sonst Welligkeit). Fällt er binnen 60 ms um 10 dB: `Muted`, Ende dort,
wo er 10 dB unter dem Wert vor dem Fall liegt (minus eine Spanne); 30 dB unter dem Start: `Decayed`; nächster Anschlag
oder Legato-Ton: `Replaced`. Gemeldet als `NoteEnd` (Engine `Event::End`), noch nicht bewertet.

Messung `kontra-cli korpus ends` (Ende ±30 ms gegen Annotation; „gestoppt“ = Pause ≥ 50 ms bis zur nächsten Note):

| Satz | gestoppt | als Muted | ≤ 30 ms | p50 | p95 | Median (Vorzeichen) | Muted ≥ 50 ms zu früh |
|---|---|---|---|---|---|---|---|
| synthetisch `staccato` (exakt) | 33 | 33 | 100 % | 7,9 ms | 9,6 ms | +7,9 ms | 0 % |
| IDMT-ST, 17 Linien | 326 (319 gefunden) | 267 | 47,6 % | 26,5 ms | 93,3 ms | −7,3 ms | 16,5 % |

Ziel „Ende abgedämpfter Noten ≤ 30 ms“: synthetisch erreicht, auf IDMT nur im Median (p50 26,5 ms), p95 verfehlt.
Die IDMT-Offsets sind Partitur-Raster wie die Onsets: Stichproben zeigen echte Fälle, die vor dem Raster enden
(idmt-st-015 Note 20: −17 dB bei +190 ms, annotiert +223 ms) und Pegelschwebungen, die als Abdämpfen gelten
(015 Note 7). Wahl des Endpunkts: 3-dB-Punkt Median −28 ms, 6 dB −18 ms, 10 dB −7 ms gegen IDMT. 36 gestoppte
Noten als `Replaced` (der nächste Anschlag kam vor dem Fall), 16 ohne Ende. Rechenzeit: Blockspitzen (2 ms) werden
einmal gelesen; `korpus measure` auf IDMT 5,4–5,5 s mit, 5,6–6,3 s ohne Notenende (im Rauschen). Echte Grenze erst
mit von Hand annotierten Aufnahmen (Hardware-Sitzung).

Nacharbeit (09.11., Fehlalarme durch Pegeleinbrüche): Ein Fall gilt erst als Abdämpfen, wenn der Pegel danach 100 ms
lang (oder bis zum nächsten Anschlag) mindestens 5 dB unter dem Wert vor dem Fall bleibt; geprüft wird 80 ms hinter dem
Audio, damit der nächste Anschlag nicht als Erholung gilt (Test `a_dip_in_level_is_not_a_mute`: 15 dB Einbruch über
40–80 ms, vorher als `Muted` gemeldet). Neue Spalte in `korpus ends`: „sounding“ = zu früh gemeldete Mutes, nach denen
die Aufnahme vor der nächsten Note wieder bis auf 10 dB an den Anfang der Note heranreicht (ein echter Fehlalarm).

| Satz | als Muted | ≤ 30 ms | p50 | p95 | zu früh (≥ 50 ms) | davon klingend |
|---|---|---|---|---|---|---|
| synthetisch `staccato`, vorher und nachher | 33 von 33 | 100 % | 7,9 ms | 9,6 ms | 0 % | 0 % |
| IDMT-ST vorher | 267 von 319 | 47,6 % | 26,5 ms | 93,3 ms | 16,5 % | 0,2 % |
| IDMT-ST nachher | 262 von 319 | 47,0 % | 26,3 ms | 83,7 ms | 15,8 % | 0,2 % |

Befund: Die „zu frühen“ Mutes auf IDMT (145) sind fast nie Pegelschwebungen. Drei Viertel liegen vor Noten, auf die
laut Raster keine Pause folgt, 50–370 ms vor der nächsten Note. Bei 117 bleibt bis zur nächsten Note Zeit zum Prüfen:
Nach 112 davon liegt die Aufnahme ≥ 10 dB unter dem Anfang der Note (105: ≥ 15 dB), Hüllkurven geprüft (etwa
idmt-st-017 Note 4: Fall bei 2,58 s auf −55 dB, Raster-Offset 2,90 s; 015 Note 7: der Anschlagsfinger dämpft 30 ms
vor dem nächsten Anschlag). Die übrigen 5 sind der nächste Anschlag, der bis zu 40 ms vor seinem Raster-Onset kommt. Die Spieler setzen also kürzer als notiert ab; die
16 % messen das Raster, nicht die Erkennung. Pegelschwebungen gab es auf IDMT kaum (5 Mutes weniger durch das Halten).
Ein Ziel „p95 ≤ 30 ms“ lässt sich mit Raster-Offsets nicht nachweisen; dafür braucht es von Hand annotierte Enden.
`korpus check` und `korpus measure` (IDMT, ±80 ms, Tonhöhe) unverändert.

Bewertung (LH-BEW-10): Die Session bewertet Noten, die die Tab gestoppt haben will (Staccato oder danach eine Pause ab
einer Achtel; ohne Akkorde, Dead/Ghost Notes, Palm-Mute, Flageoletts), nur über Kabel: `Muted` oder `Decayed` bis zum
notierten Ende plus Zeitfenster → rechtzeitig, `Muted` später → zu spät, sonst → klang in die Pause. Ein
Anschlagsfinger, der 30–60 ms vor der nächsten Note dämpft, stört dort nicht: Noten ohne Pause danach werden nicht nach
ihrem Ende bewertet.

## NNLS mit Saitenvorlagen (M4, nach 1.0), 09.11.2026

Machbarkeit, kein Produktcode: `crates/engine/tests/nnls.rs` (ignoriert; `KONTRA_IDMT=… cargo test --release -p
kontra-engine --test nnls -- --ignored --nocapture`). Rahmen wie `DyadCheck` (Anschlag + 20 ms, 140 ms, Hann),
Log-Frequenz 35 Hz–1,8 kHz mit 36 Bändern je Oktave, √-Betrag. Vorlagen: je Saite und Bund 0–20 ein steifer
Ton (B aus dem Profil, `LOG_B_PER_FRET`), Partialtöne 1/k, durch dieselbe Transformation; NNLS mit
multiplikativen Updates (300 Schritte). IDMT-Mischungen wie `korpus double-stops` (301 Doppelgriffe ohne Oktaven),
367 Einzelnoten ≥ 0,3 s mit je fünf angekündigten zweiten Tönen.

Schwelle θ auf den ungeraden Dateien gewählt, auf den geraden gemessen:

| | Doppelgriff | Einzelnote |
|---|---|---|
| informiert (Tab nennt beide Töne), θ 0,4 | 96,6 % beide | 0,7 % Fehlalarm |
| blind (Menge der Töne über θ·Max), θ 0,5 | 68,9 % genau richtig | 94,7 % genau ein richtiger Ton |
| zum Vergleich `DyadCheck` (heute, alle Dateien) | 91,7 % beide | 1,7 % Fehlalarm |
| zum Vergleich blind Klapuri (29.10.) | 45 % | 5,7 % Fehlalarm |

Alle Dateien: Vorlagen je Saite gegen eine Vorlage je Tonhöhe (B = 0) blind 69,8 / 65,1 %, informiert (θ 0,5)
88,0 / 83,4 %: die Saitensteifheit hilft wenig, aber messbar. Die Saite selbst sagt die stärkste Vorlage nicht
(45,5 % richtig, Hälften 64,8 % und 23,4 %); dafür bleibt R7. Rechenzeit grob: 84 Vorlagen, Gram-Matrix einmal,
300 Schritte ≈ 2 M Multiplikationen je Rahmen.

Urteil: informiert etwas besser als `DyadCheck` bei weniger Fehlalarmen, blind deutlich besser als Klapuri, aber
mit 69 % weit von brauchbar. Risiken: Vorlagen ohne Anschlag und Abklingen, nur ein Bass (IDMT), Mischungen statt
echter Doppelgriffe, Oktaven nicht geprüft. Nächster Schritt nach 1.0: Vorlagen aus Einzelnoten lernen (je Bass),
echte Doppelgriffe des Eigentümers, Akkorde (Gitarre) mit M3 als Kandidatenfilter.

## Meldezeit ab E1 (LH-NF-15, Runde 23), 26.11.2026

Ziel: p95 ab E1 höchstens 70 ms auch auf `line-5` (74,7) und `hum-line` (72,0). `korpus check` Release, IDMT
`korpus measure` wie in der CI.

Aufschlüsselung (je Note, Median der Meldezeit nach Tonhöhe; `line-5`, vorher): E1 76, F1 73, F#1 73, G1 61 (Sprung
durch die 10,7-ms-Blöcke des Korpus), A1 59, D2 52, A2 45, ab C3 40–48. Der Onset-Fehler ist 0 (die Anschlagzeit steht
nicht im Weg), das Brummfilter (`Dehum`) rechnet je Sample und verzögert nicht; `hum-line` ist langsam, weil der Satz
nur E1 bis A2 hat. Die Zeit einer Note der Periode T:

| Anteil | E1 (T = 24,3 ms) |
|---|---|
| Anschlag-Überspringen (`attack_skip_s`) | 12 ms |
| Signal, bis die Periode eindeutig ist (`hear_free`: Fenster 1 T + Lags 1,06 T) | 2,06 T = 50 ms |
| zweite, gleiche Schätzung (`try_early`, 5 ms Schritt) | 5 ms |
| Block des Korpus (512 Samples), bis die Note beim Aufrufer ist | 0–10,7 ms, im Mittel 5 |
| Summe | 67 ms + Block = 73–76 ms |

Das lange Fenster der Fünfsaiter (`needed()`) spielt für die frühe Meldung keine Rolle; die 74,7 statt 69,3 ms von
`line-5` sind die Lage der Noten im Blockraster (E1 76 gegen 73 ms auf `line-4`).

Versuche (p95 ab E1 `line-4` / `line-5` / `hum-line`; unter E1 `line-5`; IDMT Präzision / erste Meldung richtig /
zurückgenommen; Rest der Sätze und Techniken jeweils unverändert, wo nicht genannt):

| Versuch | line-4 | line-5 | hum | <E1 | IDMT Präz. | erste Meldung | zurückgenommen |
|---|---|---|---|---|---|---|---|
| Ausgang | 69,3 | 74,7 | 72,0 | 94,7 | 82,5 | 97,6 | 5 |
| Fenster kürzer (Anteil 0,42 statt 0,49) | 61,3 | 64,0 | 68,0 | 84,0 | 82,7 | 96,7 | 7 |
| Fenster 0,45 | 66,7 | 65,3 | 69,3 | 84,0 | 82,6 | 97,4 | 6 |
| Schritt 2,5 statt 5 ms | 64,0 | 64,0 | 69,3 | 92,0 | 82,6 | 96,5 | 7 |
| Anschlag-Überspringen 8 statt 12 ms | 64,0 | 64,0 | 69,3 | 94,7 | 80,6 | 97,1 | 3 |
| eine Schätzung genügt ab Sicherheit 0,90 | 61,3 | 64,0 | 68,0 | 84,0 | 82,6 | 96,9 | 6 |
| ab 0,80 | 61,3 | 64,0 | 66,7 | 84,0 | 82,6 | 96,0 | 7 |
| ab 0,95 und 0,97 (gleich) | 61,3 | 64,0 | 68,0 | 84,0 | 82,5 | 97,4 | 5 |
| Fenster 0,42 + Schritt 2,5 | 60,0 | 64,0 | 65,3 | 84,0 | 82,8 | 95,9 | 9 |
| Fenster 0,42 + ab 0,95 | 60,0 | 64,0 | 64,0 | 84,0 | 82,8 | 96,4 | 7 |
| ab 0,97, aber erst bei 2,25 Perioden Audio (genug für `refine_hz`) | 69,3 | 74,7 | 72,0 | 94,7 | 82,5 | 97,1 | 5 |
| ab 0,97 und `refine_hz` mit kürzerem Fenster (1,75 Perioden) | 61,3 | 64,0 | 68,0 | 84,0 | 82,5 | 97,2 | 5 |

Das Überspringen von 8 ms ist eine Sackgasse: IDMT Erkennung 91,6 / 82,5 → 90,5 / 80,6 %, `room-double-backing` und
Slide-Technik (15 → 20 %) ändern sich, Falschnoten mehr. Alle anderen Hebel erreichen das Ziel; gewählt ist der mit
der kleinsten Wirkung: Eine Schätzung genügt ab Sicherheit 0,97 (`SURE_CONFIDENCE`, `tracker/expect.rs`). Saubere
Noten erreichen 0,97, Anschläge mit Rauschen und Griffgeräusch nicht; die Rückfallebene (volles Fenster mit dem
letzten Wort) bleibt. Ein Gewinn von 5 ms im Signal springt im Korpus auf 10,7 ms, weil Blöcke einrasten: Die Spanne
bis 70 ms hängt an der Lage der Noten im Raster (`hum-line` 68,0, 2 ms Reserve).

Preis: Die frühe Schätzung (2,06 Perioden) hat zu wenig Audio für `refine_hz` (2,25 Perioden); ihre Cent liegen bis
etwa 8 ct daneben, das volle Fenster revidiert sie (`PitchRevision`, Grenze 2 ct), und die Session beurteilt die Note
ein zweites Mal (`Judged` zweimal für denselben Index). Synthetische Sätze: 3143 → 4169 Revisionen in `korpus
check`; echte IDMT-Aufnahmen 580 → 581 (kein Unterschied: ihre Noten erreichen die Sicherheit 0,97 selten früh).
Wer erst bei 2,25 Perioden meldet, spart auf E1 nichts (der erste Versuch fällt dort schon auf 55 ms); ein kürzeres
Fenster in `refine_hz` ließ die Revisionen bestehen.

## Ergebnisse

Stand der Umsetzung bis 23.12.2026. Notenende (E5), NNLS (M4) und Meldezeit (LH-NF-15) stehen oben; offene Punkte
stehen in den Issues auf Gitea.

### R1 bis R9 (umgesetzt oder abgelehnt)

R1 Meldezeit (LH-NF-15): YIN ab dem Anschlag mit wachsendem Fenster (1 Periode, Bestätigung), das volle Fenster
revidiert in beide Richtungen, auch nur die Cent. Prototyp: IDMT Median 79 → 61 ms, `line-4`/`line-5` p95 81 → 69, 100
→ 80 ms, Endgenauigkeit gleich; erste Meldung 1–2,5 Punkte öfter falsch, Fingertipp vor dem Anschlag wird Note. Nur
zusammen mit „Note zurückgenommen“ und vorläufigem Urteil in der Session. Umgesetzt in #206 (LH-BEW-15): freie
Schätzung ab dem Anschlag mit Lags bis 1,06 Perioden, zweimal gleich; `NoteRetraction` für einen früh gemeldeten
Vorläufer, die Session nimmt das Urteil zurück. `korpus check` p95 `line-4` 81 → 69, `line-5` 100 → 80 ms (LH-NF-15: 4
Saiten erfüllt). IDMT p50/p90 90,5/124,8 → 75,5/111,0 ms, FiloBass p50 88,5 → 86,5 ms; Endgenauigkeit IDMT 95,3 → 95,3
%, FiloBass 74,5 → 74,5 %, mit `--expect` IDMT 95,5 → 95,3 %; erste Meldung IDMT 94,7 → 93,6 %, FiloBass 64,4 → 61,2
%. Falsche Noten weniger (IDMT 1060 → 1052 Meldungen), 5 zurückgenommen. Lags über zwei Perioden (Oktave darunter
sichtbar) gaben den Gewinn fast ganz zurück (`line-5` 97 ms). R2-Nachtrag: Flageoletts im Korpus nicht mehr erwartet,
Zahlen unverändert.

R2 Erwartete Note an die Erkennung, nur als Torwächter der ersten Meldung, nie als Entscheider: locker gewertet machte
sie aus falsch gespielten Noten zwei- bis dreimal so viele Treffer (IDMT +1: 16 → 47, FiloBass −1: 53 → 97). Grundlage
für R7 und R8. Umgesetzt in #203 (LH-BEW-14): Session → Eingang (rtrb) → `NoteTracker::expect`; `korpus measure
--expect [--expect-shift N]`. Ohne wachsendes Fenster (R1) ist der Gewinn klein: erste Meldung IDMT 94,7 → 95,1 %,
FiloBass 64,4 → 65,2 %, IDMT Median 90,5 → 85,2 ms; Endgenauigkeit 95,3 → 95,5 % bzw. 74,5 → 74,4 %. Falsche Erwartung
(±1, ±12, +5): Endurteil nie öfter auf der verschobenen Tonhöhe als ohne; erste Meldung bis +6 (FiloBass −1: 104 →
110), danach korrigiert. Toleranzen auf der Hälfte der Dateien bestätigt, auf der anderen gleich.

R3 Gerätezeitstempel (cpal `capture`/`playback`) mit DLL statt Anker am ersten Callback. Simulation: heute 37 ms
Fehler bei anderem Quantum als beim Kalibrieren, zwei Geräte nach 5 min p95 24 ms; mit Stempeln < 0,2 ms. Messung
10.11. (Scarlett Solo, Ausgang per Kabel im Eingang, PipeWire, Block 128): Die Stempel von Ein- und Ausgang liegen auf
einer Uhr (CLOCK_MONOTONIC); je Klick aus den Stempeln 17,1–17,5 ms über drei Öffnungen, mit dem Anker am ersten
Callback 24,9–30,8 ms. Erster Schritt (#249): Start von Ein- und Ausgang aus dem Vorlauf des Geräts, frühester
Schätzwert der ersten halben Sekunde, danach fest. Abwechselnd je 8 Öffnungen: vorher Median 25,0 ms, Streuung (SD)
2,5 ms (22,5–29,1); nachher 17,4 ms, SD 1,7 ms (13,6–18,8). Der Rest der Streuung kommt nicht aus den Stempeln (je
Klick ±0,4 ms). Messung 11.11. (Runde 20, Scarlett per Kabel, Block 128, `kontra-cli check --loopback-tones N`,
Verzögerung je Ton): 8 Öffnungen mit je 100 Tönen (alle gehört): Mediane 14,9–18,9 ms, einmal 12,3 ms (4 Xruns);
innerhalb eines Laufs nach den ersten 7 s SD 0,03–0,60 ms. In den ersten Sekunden schwingt der Wert in 5 von 8 Läufen
um 1–2 ms ein (einmal 5,3 → 14,4 ms, einmal bis etwa 15 s), einmal springt er bei einem Xrun um einen Block. Die
Streuung von R3 entsteht also vor allem beim Öffnen und im Einschwingen, danach nur bei Xruns. 20 Minuten am Stück
(2000 Töne, alle gehört): keine Drift (5,2 min lang genau 14,750 ms; dieselbe Uhr für beide Seiten), zeitweise ein Hin
und Her um 0,25 ms (Erkennung), aber Sprünge um genau einen Block (±128 Frames, 2,67 ms) bei 10,5, 15,9, 17,7 und 17,9
min, dazu zweimal ein Einschwingen über einige Sekunden wie am Anfang (die ersten 7 s: 8 → 17 → 14,9 ms); 8 Xruns, der
Rechner baute nebenher. Folgerung: „Eingang folgt Ausgang“ (Drift zweier Uhren) hilft hier nicht; nötig sind
Zeitstempel, die einen verlorenen Block mitzählen, und ein Start ohne Einschwingen. Zwei Geräte (eingebaute Karte und
Scarlett) sind ungemessen. Dabei gefunden: `LiveTake` übergab den ganzen Plan auf einmal, der Player hält 48 Stimmen;
jetzt rollend 2 s voraus (die erste Messreihe hörte deshalb nur 48 Töne je Lauf). In der Windows-VM (11.11., WASAPI,
Block 480, Scarlett per Kabel, je 4 bis 6 Öffnungen im Wechsel): `main` 265–280 ms, R3 249–258 ms, beide meist ±0–3
ms. R3 erkannte dabei öfter nur 3 bis 5 der 12 Töne (`main` meist 12); Xruns 0–5 auf beiden Seiten. Zwei Läufe hingen,
beide, während ein zweites Skript dasselbe Gerät öffnete; allein lief keiner fest (16 Läufe). Das emulierte USB macht
die Zahlen unsicher: auf echtem Windows wiederholen.

R4 Latenz per Loopback oder Gerät, nicht per Klick: die Klick-Kalibrierung zieht die Neigung des Spielers ab (15 ms
früh gilt als „Auf den Punkt“). Klick zeigt danach nur „deine Neigung“; LH-EIN-14 und LH-BEW-09 passen sich an.
Umgesetzt in #202 (LH-EIN-05): „Mit Kabel messen“, die Klicks zeigen danach die Neigung.

R5 pYIN statt fester Schwelle: abgelehnt, bei gleicher Meldezeit schlechter (IDMT 91,6 → 90 %, Leerlauf 41 → 48/min);
der Vorteil kam nur vom Warten.

R6 Techniken ehrlich messen: IDMT-SMT-Bass (Einzelnoten, drei Bässe) als zweiter Satz; Slap 80 → 42 %, Pop 66 → 15 %
auf fremden Bässen. Schwellen auf beiden Sätzen wählen; Merkmale nach Abeßer erst mit mehr Bässen. Umgesetzt 29.10. in
#204 (`tech-sb`): Konverter `idmt-sb`, `korpus techniques` je Bass mit Zeilen für Palm Mute, Vibrato und Bending
(müssen normal bleiben), `make korpus-real`. Richtig je Bass (Fame = Bass der Linien / Warwick / Yamaha): Slap 67 / 19
/ 44 %, Pop 30 / 1 / 14 %, Dead Note 99 / 97 / 95 %, normal 98 / 100 / 90 %. Nebenbefund „Vibrato 15,6 % als Muted,
Bending 8 %“ kam vom Konverter des Prototyps: Er setzte den Einsatz auf ein leises Antippen der Saite 100–400 ms vor
dem Anschlag, Kontra hörte dort richtig eine tonlose Note. Mit dem Einsatz am Anschlag: Vibrato 99,8 %, Bending 100 %,
Palm Mute 100 %; normale Noten als Technik 9,7 → 1,8 %. Schwellen bleiben: Neu gewählt auf Linien + Einzelnoten
(Raster über alle fünf Schwellen, je ohne einen Bass gewählt und an ihm geprüft) gewinnt Slap nur auf Kosten von Pop
oder normalen Noten. Bestes Maß (Mittel der F1): Einzelnoten Slap 43 → 59 %, Pop 15 → 17 %, aber normale Noten als
Technik 1,8 → 9,2 %, Linien 1,4 → 6,1 %. Mit der Bedingung „nicht mehr Fehlalarme als heute“: Slap 43 → 53 %, Pop 15 →
8 %, Linien-Pop 66 → 20 %. Die zwei Merkmale (Höhenanteil, Abklingen) tragen nicht über Bässe: am Warwick wird ein Pop
zu 79 % als normal gehört. Merkmale nach Abeßer erst mit Aufnahmen weiterer Bässe und Spieler, sonst lernt der
Klassifikator einen Bass.

R7 Saite erkennen über Inharmonizität (Prototyp 29.10.: 93,8 % auf fremden Bässen bei Zufall 41,5 %, echte Linien 76
%, Palm-Mute nicht); Urteil etwa 280 ms nach dem Anschlag. Kandidaten aus R2. Umgesetzt (LH-BEW-16):
`InharmonicityMeter` und `StringModel` (dsp), Prüfung im `NoteTracker` nach jeder Note mit Saite aus der Tab,
`StringVerdict` bis zur Session, Zeile in der Auswertung; a_Saite im Profil (`Instrument::string_log_b`, nur
E1/A1/D2/G2 bundiert). `kontra-cli korpus strings [--held-out]`, Kandidaten bundiert 0–20 (Zufall 32,8 %):
IDMT-SMT-Bass je Bass mit Werten der anderen beiden 97,8 % richtig bei 93,0 % mit Aussage (Bass 1/2/3: 100/95,2/97,8
%), tiefster Bund 48,5 %; IDMT-ST-Linien 93,2 % bei 58,6 % nach R1 (< 0,2 s 90 % bei 39 %, 0,2–0,5 s 93 % bei 60 %, >
0,5 s 96 % bei 67 %). Palm-Mute: Abklingen über 30 dB/s in den ersten 100 ms und in der Tab markiert ohne Aussage, die
übrigen weiter beim Zufall. Die Schwelle 14 Teiltöne ist auf IDMT-ST gewählt (mit 6: 84 % bei allen Noten).
Notenerkennung unverändert (`korpus check`, `measure` IDMT-ST/FiloBass, `techniques` gleich wie vorher). Andere Mensur
und Saiten verschieben a_Saite. Nacharbeit (30.10., Branch `followups`): Eine Note, deren erste Meldung einen Halbton
daneben lag (flacher Anfang), bekam keine Saitenprüfung; seit der Tonhöhen-Korrektur wird sie neu geplant. IDMT-ST
geprüft 648 → 654 Noten, 93,2 % richtig bei 58,6 % unverändert; IDMT-SMT-Bass je Bass gleich (Bass 2 466 → 470 Noten,
95,2 %); `korpus check` gleich. Die Auswertung nennt Noten ohne Saitenwerte auch neben erkannten (Fünfsaiter).

R8 Doppelgriffe erkennen, wenn die Tab beide Töne vorgibt (Klapuri 2006): 95 % erkannt, 2,1 % Fehlalarm; Oktaven
nicht. Teil von M1 (LH-BEW-11). Umgesetzt in #205: `DyadCheck` im Tracker, Urteil `DoubleStopVerdict` je Anschlag,
Session wertet beide Töne (beide → zwei Treffer, einer → der andere ausgelassen). `korpus check`: synthetisch 168/168
beide, Oktaven 0 Aussagen, Einzelnoten 0 % (4 Sätze + room-double); `korpus double-stops` IDMT: Mischungen 82,1 %
(307, davon 44 ohne Urteil), Einzelnoten im ganzen Stück 1,7 % als beide, 9 von 3680 als der andere Ton. FiloBass
(Kontrabass, Demucs-Stems): 77,8 % / 7,4 % Fehlalarm, offen; über Mikrofon aus (Runde 17, nach der alten Zählung).
Anschläge ohne Urteil zählen seit der Nacharbeit zu #205 im Nenner mit (vorher IDMT 95,8 % von 263, 1,8 %; FiloBass
12,3 % Fehlalarm). Unbewiesen: echte Doppelgriffe (Aufnahme mit dem Eigentümer, ~15 min). Nacharbeit (30.10., Branch
`cleanup`): Die 44 Mischungen ohne Urteil waren ein Messfehler. Die Ausschnitte wurden an den Annotationen hart
geschnitten (Taktraster, meist 20–50 ms vor dem Anschlag, mitten in der Welle); der Knack am Schnitt füllt das
40-ms-Gedächtnis des Onset-Detektors, der Anschlag danach hebt sich nicht ab (41 der 44: auch ein Ton allein so
geschnitten ohne Onset). Ausschnitte blenden jetzt 2 ms ein und aus: IDMT 82,1 → 91,5 % (307, ohne Urteil 44 → 13),
Einzelnoten unverändert 1,7 %, 9 als der andere Ton; FiloBass unverändert 77,8 % / 7,4 % (dort keine Mischung ohne
Urteil). Die übrigen 13: Annotation weiter als 80 ms vom Anschlag oder Anschlag vor dem Schnitt (Diagnose mit Schnitt
am erkannten Anschlag: 0 ohne Urteil, 95,4 %); eine Grenze der Annotation, nicht der Erkennung.

Seit Runde 17 (30.10.) über Mikrofon aus, bis Aufnahmen da sind (FiloBass 12,2 % Fehlalarm).

R9 Time-Stretch: kürzerer Steuer-Vorlauf (win/16) spart 37 ms (Standard) bzw. 75 ms (Fine), Messwerte gleich; Doku:
Fine kostet 133 ms mehr, nicht 85. Zwei Auflösungen: abgelehnt. Umgesetzt in #200: Standard 133 → 96 ms, Fine 267 →
192 ms.

### H1: Rundlauf, Puffer und Echtzeit-Priorität (13./14.10.)

E-Bass, Scarlett Solo. Rundlauf 41–45 ms, über den 30 ms von LH-NF-01. Kontra forderte keinen Puffer an, PipeWire
blieb bei 1024 Frames; erzwungenes Quantum 256/128/64: 28/20/16 ms, keine Xruns. Live-Streams fordern 128 an. Nachtrag
14.10. (nativer PipeWire-Host): 128 Frames kommen als `node.latency` an, das Quantum folgt. Software-Schleife
(temporärer Null-Knoten `Audio/Duplex`, danach entfernt; nicht am echten Ausgang), Release-Build, Rechner unter Last
(Load 9–14), je Lauf 12 Töne:

| Weg | Block | Rundlauf (Median) | Streuung max. | Xruns je Lauf |
|---|---|---|---|---|
| ALSA-Plugin, Standard | 512 | 21,5 ms | 0 | 0 |
| PipeWire, Standard | 1024 (Quantum) | 42,8 ms | 0 | 0 |
| ALSA-Plugin, 128 ohne Echtzeit | 128 | 5,3–13,4 ms | bis 2,7 ms | 0–17 |
| PipeWire, 128 ohne Echtzeit | 128 | 5,4–21,4 ms | bis 62 ms, Töne fehlen | 0–16 |
| beide, 128 mit Echtzeit-Priorität | 128 | 5,4 ms | 0 | 0 (6 von 6 Läufen) |

Ohne Echtzeit-Priorität verliert der Audio-Thread unter Last Blöcke (cpals PipeWire-Host verarbeitet im Thread seiner
Hauptschleife). Kontra fordert jetzt im ersten Callback `SCHED_FIFO` an (Priorität 80, unter PipeWires 88); das geht
nur mit RLIMIT_RTPRIO (z. B. Gruppe `realtime`), sonst bleibt es beim Alten; `kontra-cli check` meldet, ob es gewährt
wurde. rtkit (D-Bus) für alle anderen bietet cpal nur über audio_thread_priority (MPL-2.0). Die Software-Schleife
misst nur Puffer und Planung, nicht den Wandler: am Solo gilt weiter die Messung oben (128: 20 ms).

### A5: Verwechslung nach Intervall und Register

`korpus confusion`. IDMT (29.10., ±80 ms): C1–B1 90,8 % richtig (10 „other“, 11 verpasst), C2–B2 92,3 % (13 Halbtöne
daneben), C3–B3 68,2 %, C4–B4 12,5 % (11 von 16 zwei Oktaven tiefer gehört: Flageoletts, die Bewertung lässt sie in
jeder Oktave gelten). Oktavfehler bei tiefen Tönen kaum (3 von 346 und 3 von 542).

### E6: Rauschboden bei der Kalibrierung (LH-EIN-16)

Beim Einzählen misst der Onset-Detektor den Pegel im Anschlagband (10. Perzentil), die Schwelle liegt 6 dB darüber
(−62 bis −40 dB) und gilt je Eingang. Messung (synthetisch, weißes Rauschen): Am Kabel gab es schon vorher 0
Falschnoten je Minute bei −70 bis −35 dBFS (die Spitzenwahl vergleicht mit dem eigenen Mittel); die Schwelle steigt
bei −50 dBFS auf −53, bei −40 auf −43 dB, gefunden wie vorher (leise Anschläge verliert das Rauschen selbst, nicht die
Schwelle). Gewinn am Mikrofon (P6) im leisen Raum: die feste Schwelle −48 dB verlor leise Anschläge, jetzt −62.
`room-double` auf −30 dBFS Spitze bei Rauschen −80 dBFS: Recall 14,7 % → 100 %, auf −40 dBFS 0 → 57,7 %; `idle-room`
weiter 0 Falschnoten. Korpus (`korpus check`, IDMT, Techniken, FiloBass) unverändert: er läuft ohne Kalibrierung.

### E8: Brummen vor der Erkennung entfernen (Eigentümer, 29.10.)

Netzfrequenz verfolgen (49,8–50,2 Hz, 60 Hz), Grundton und Obertöne abziehen statt sperren; Noten auf derselben
Frequenz (G1, G2) bleiben (`crates/dsp/src/dehum.rs`, für jeden Eingang vor Anschlag und Tonhöhe). Gelernt wird nur in
ruhigen, stetigen 100-ms-Blöcken, abgezogen erst nach 2 s stetigem Brummen; ein gehaltener G1 (5 s) wird nicht
gelernt. Knackser auf Brummen sind jetzt tonlos statt `over_background` mit 31,35. Neuer Satz `hum-line` (E1 bis A2
auf Brummen −40 dBFS): Cent-Mittel 3,68 → 1,76, p95 12,35 → 6,57, max 17,8 → 9,1 (vor R1; mit der frühen Meldung aus
R1 2,05 / 7,58 / 10,76). IDMT, IDMT am Laptop-Eingang, Techniken und FiloBass unverändert (IDMT neu umgewandelt: 91,6
% / 81,9 %), übrige Sätze gleich, 0 Falschnoten je Minute. Rechenzeit etwa 2 ms je Sekunde Audio. Hört das Brummen auf
oder wird leiser, endet der Abzug nach zwei ruhigen Perioden (40 ms), nicht erst nach 1 s (sonst Phantom-Brummen,
Review #198). Den Sprung bis dahin fängt die F3-Regel ab: Sie prüft das Signal vor dem Abzug. Schnelle Drift
(49,8→50,2 Hz in 7 s) kann nach einer Note als Legato-Ton auf dem Raster auftauchen; bleibt offen als Kleinigkeit
(Eigentümer, Runde 17), Legato wie vorher. Ohne Brummen tauchten im Leerlauf Tonhöhen aus Abdämpf-Geräusch auf
(idle-room 2 je Minute); tote Noten (`Muted`) gelten deshalb abseits der Noten nicht mehr als eigene Note. Die
Hintergrund-Regel von F3 bleibt als zweite Linie: für die ersten Sekunden, bevor das Brummen gefunden ist, und für die
noch klingende Note (ohne sie scheitern zwei F3-Tests). Bei Spiel ohne Pause länger als 8 s wird nicht mehr abgezogen
(das Netz driftet vom Modell).

Warum 8 s bleiben: gemessen, nicht umgebaut (23.12.). Synthetische Linie ohne Pause auf Brummen −40 dBFS, übriges
Brummen gegen das ursprüngliche nach 6–8 s: stabiles Netz −45 dB, Drift 1 mHz/s −13, 3 mHz/s −4, 10 mHz/s +3. Länger
abziehen (`HOLD_S` groß) macht es bei 3 mHz/s nach 12 s lauter statt leiser. Weiterlernen unter Noten (Prototyp
außerhalb von Kontra: Phasenregelung über 1–3 s, nur Blöcke nahe am Modell) hält bei Tönen von 1,2 s bis 3 mHz/s (−5
bis −44 dB); bei Achteln ab 1 mHz/s fällt es aus dem Tritt und fügt bis 6 dB hinzu: Anschläge streuen in die
Netzlinien stärker, als das Brummen laut ist. 8 s bleiben; danach greift die F3-Regel.

### Techniken an echten Aufnahmen (LH-BEW-06)

12.10.: Die IDMT-Labels (Slap-Daumen, Slap-Pop, Dead Notes, Slide) gehen jetzt mit in den Korpus; `kontra-cli korpus
techniques` zeigt je Technik, was erkannt wurde (CI: Bericht). Erster Stand dort: Slap 0 %, Pop 2 %, Ghost 14 %; die
Helligkeit der ersten 8 ms ab dem gemeldeten Anschlag trennt echte Slaps nicht (Median 0,002, Schwelle 0,12; die
Synthese war zu hell), und bei 80 % der Noten lag der Pegel nach 60 ms beim Melden noch nicht vor. Neu
(`dsp::strike`): am Spitzenwert des Anschlags ausgerichtet, Energieanteil über 1,5 kHz in 10 ms und Pegel 60–80 ms
danach; das Urteil fällt, sobald 110 ms Audio da sind, sonst später als Korrektur (`TechniqueRevision`, Engine-Event,
Session bewertet die Note neu). IDMT: Slap 79 %, Pop 70 %, Ghost 96 %, normale Anschläge 1,7 % mit erfundener Technik
(vorher 0); Recall/Präzision unverändert 87,9/78,2 %. Die Schwellen sind an denselben Aufnahmen gewählt (ein Bass, ein
Spieler): Überanpassung. Synthese an IDMT angeglichen (Slap und Pop fallen nach dem Anschlag schnell ab, Daumen-Schlag
tiefer): Technik-Korpus 95,8 % (vorher 91,7 %). Slides damals 0 von 20.

13.10., Slides: Befund an den 20 IDMT-Slides: IDMT markiert die Ausgangsnote; sie wird normal angeschlagen und gleitet
150–350 ms später um 1 oder 2 Bünde (`modulationFrequencyRange` 100/200 Cent, Zielton nicht annotiert), immer
aufwärts, meist auf eine andere Saite weiter. Die alte Auswertung verglich das Slide-Label mit dem Anschlag der
Ausgangsnote, also 0 von 20 per Definition. Neu: Import als `slide_cents` an der Note (Technik bleibt der Anschlag,
bei SP Pop), `korpus techniques` sucht den Slide dort, wo Kontra ihn meldet (Ankunft vor der nächsten Note). Damit
ehrlich vorher: 0 von 20 (10 als Hammer-on, 4 als neuer Anschlag, 6 nicht gehört). Bundierte Slides gleiten nicht, sie
springen von Bund zu Bund: über einen Bund ist der Übergang 0–22 ms lang, ein synthetischer Hammer-on 2–24 ms; über
die Tonhöhe allein nicht trennbar. Über zwei Bünde ruht die Tonhöhe 20–40 ms auf dem Bund dazwischen: neue Regel
(`Change`, ≥ 2 übereinstimmende Schätzungen und dann ≥ 50 Cent weiter = Bund passiert → Slide). Nachher: Slide 3 von
20 (alle erkannten Zwei-Bund-Slides; der vierte kommt als Anschlag an), Recall/Präzision 89,6/79,7 % unverändert, Slap
78,8 %, Ghost 96,4 % unverändert; Pop 32 von 46 unverändert (Zeile jetzt 50 mit den vier Pop-Slides aus Datei 013, die
bisher in der Slide-Zeile standen), normale Anschläge 90,3 % richtig (663 von 734, vorher 647 von 718; 2 bisherige
Hammer-on-Fehlalarme heißen jetzt Slide); Technik-Korpus 95,8 % unverändert. Verworfen: Anschläge mit schwachem
Anstieg (< 1,4) bei 1–2 Halbtönen Abstand als Slide (5 Slides mehr, aber 4–9 echte Anschläge verloren). Nicht gehört:
4 Slides in 013 (Ausgangston nach dem Pop 30–40 Cent zu hoch, das Ziel liegt dann unter 80 Cent).

13.10., eigener Bass: Slap 8 von 8 als Dead Note, Pop 6 von 8 als normaler Ton (ohne Übersteuern). Hammer-on 4/4.
Messung (`dsp::strike`): die Slaps sind hell (Höhenanteil 1,5–3 %), aber nach 60 ms fast still (Rest 4–15 %;
IDMT-Slaps ≥ 28 %); die Pops nicht heller als Zupfen (0,3–0,9 %). „Hell und kurz = Slap“ bringt 7 von 8 Slaps, kostet
aber IDMT-Dead-Notes (27 → 21 von 28, auch sie sind hell); verworfen.

## Recherche (Quellen und Ausgangslage)

Nine points, ranked by benefit for the player. Lines refer to `main` as of 29.10. (may have shifted slightly).

### 1. Report time: YIN window tied to the lowest note of the range, not the played note (M)
- `tracker.rs:441` sets `window_s = 1.0 / config.min_hz`; `Yin::needed()` = window + `tau_max`, i.e. two periods of `min_hz` (`yin.rs:79-82`).
- `min_hz` is two semitones below the lowest string (`instrument.rs:157-161`): 4-string D1 36.7 Hz → 54.6 ms; 5-string A0 27.5 Hz → 72.8 ms.
- Plus attack skip 12 ms (`tracker.rs:147`) and a second agreeing estimate 5 ms later → about 72 / 90 ms; measured 81 / 100 ms (target LH-NF-15: 70 ms).
- The second estimate overlaps the first by ~90 %, little independent information.
- Research: Fonseca & Tavares (SBCM 2019, RITA 2020): f0 at the finger pluck of the electric bass with the Absolute Difference Function, latency 1.1 fundamental periods (~27 ms on low E), half YIN's error rate at equal latency. Derrien (DAFx-14, ESPRIT) near one period.
- Proposal: YIN from the attack with a growing window (tau_max limited by available samples); report early when a clear dip lies well below tau_max; or a ~1-period method. Risk: octave errors upward (sub-octave invisible in short window); remedy: expected note (2) and revisions both ways (today only upward, `Steps`).
- Gain: A1 ~36 ms of audio instead of 55, notes from D2 under 30 ms.

### 2. Tracker does not know the expected note (M)
- `NoteTracker` only gets instrument and input (`TrackerConfig::for_instrument`, `tracker.rs:121`). The session knows note and time from the tab but uses them only when comparing. Detection decides blind with heuristics (`THUMP_*`, `OCTAVE_TOLERANCE` in `yin.rs:13-35`).
- Research: score-informed assessment (Benetos, Klapuri & Dixon EUSIPCO 2012; Wang, Ewert & Dixon TASLP 2017; Songs2See).
- Proposal: session passes the expected notes of the next window down (neighbour layer only). Detection first checks "is it the expected note?" (CMNDF at its period and at the octave below); free estimate keeps running and has the last word, so an invented tone never becomes a hit.
- Gain: earlier, surer report (basis for 1); fewer octave/semitone errors in the weak register (C3–B3 68.2 % right, C2–B2 13 semitones off; Ergebnisse, A5).

### 3. Device timestamps dropped; timeline starts at the first callback (M)
- Input and output ignore `InputCallbackInfo`/`OutputCallbackInfo` (`drivers/src/audio.rs:662`, `:815`). (#186 now passes the capture stamp for input gaps.)
- Time = `clock.now_s()` at first block, then counting samples (`input.rs:437-440`, `player.rs:262-264`), "calibration absorbs the rest" — only if the error is the same at every start; it varies with thread wake-up and quantum (PipeWire default 1024 frames = 21 ms). Another program changing the quantum invalidates calibration.
- Drift between input and output clock not corrected; only the monitor buffer is capped (`player.rs:35`, `:480`). Matters for separate devices (laptop jack in, USB/HDMI out).
- Practice: cpal 0.18.2 PipeWire host gives capture/playback as `now ∓ pw_time.delay` on CLOCK_MONOTONIC (`cpal-0.18.2/src/host/pipewire/stream.rs:329-348`), same clock as `Instant`. Map sample counters to system time with a DLL (Adriaensen, "Using a DLL to filter time"; JACK, PipeWire).
- Gain: same timeline at every start, device latency known without calibration, no drift with separate devices; "on the point ±5 ms" (LH-BEW-08) measurable.

### 4. "Play on the click" calibration folds the player's lean into latency (S–M)
- `session/src/calibration.rs:80-106` takes the median of attack minus click as system latency. Loopback only in `kontra-cli check` (`session/src/check.rs`).
- A player habitually 15 ms early gets 15 ms too little latency and then counts as on time — what LH-BEW-08 and LH-EIN-14 want to show. `latency.max(0.0)` (line 105) hides a lean larger than the latency.
- Research: negative mean asynchrony, typically tens of ms, smaller for musicians but not zero (Repp 2005; Repp & Su 2013). DAWs measure latency by loopback (`jack_iodelay`) or take it from the driver.
- Proposal: latency from device (3) or loopback in the app; "on the click" only without cable, result shown separately as "your lean".

### 5. Fixed YIN threshold and hard decisions instead of pYIN (M)
- Fixed threshold 0.15 and "first dip" (`yin.rs:13`, `:230-251`), then hand-picked octave and thump rules; confidence limit 0.6 (`tracker.rs:150`); after 150 ms timeout best estimate reported without agreement (`tracker.rs:718`); attack without pitch → dead note (`tracker.rs:770-775`).
- Research: pYIN (Mauch & Dixon, ICASSP 2014): prior over the threshold → several candidates with probabilities plus voicing probability; HMM/Viterbi picks the path; real time: fixed-lag Viterbi over the 5-ms estimates.
- Gain: octave/semitone decisions by probability instead of rules tuned on FiloBass/IDMT; voicing probability tells "no tone" from "dead note" (helps F3).
- Licence: Vamp reference is GPL → paper only. librosa `pyin` is ISC, may be read.

### 6. Technique thresholds chosen and measured on the same 17 lines (M)
- `strike.rs:12-13`: thresholds chosen on IDMT-SMT-Bass-Single-Track and measured on it; overfitting admitted (one bass, one player; Ergebnisse, Techniken). Pop 32/46, slides 3/20; one-fret slides not separable from hammer-on (IDMT has no hammer-on recordings).
- `testdata/korpus/QUELLEN.md:15`: IDMT-SMT-Bass (~4300 single notes) not loaded, converter missing.
- Research: Abeßer, Lukashevich & Schuller (ICASSP 2010) on this data: plucking styles (incl. slap thumb, slap pop, muted) 93.25 %, expression styles 95.61 %; features + feature selection (+27 points).
- Proposal: load single-note set as held-out test set (local only, CC BY-NC-ND); leave-one-file-out for thresholds; features like Abeßer (spectral centroid over time, decay per partial, inharmonicity).

### 7. No string detection: right note on wrong string goes unnoticed (L)
- Scoring knows only pitch; string assumed from tab. LH-BEW-12 wants intonation per string and position; LH-ANZ-05, LH-LRN-02 rely on positions. `intonation.rs` already measures fundamental apart from sharp partials.
- Research: Abeßer (CMMR 2012) string detection on bass F = 0.93 (4 classes), humans F = 0.26; Kehling et al. (DAFx-14) tab transcription with inharmonicity-robust partial tracking: string 82 %, plucking 93 %.
- With the expected note (2) it becomes a yes/no between 2–3 candidates.

### 8. Double stops: Kontra hears one tone (M)
- Tracker monophonic; M1 and LH-BEW-11 planned, M4 (NNLS) after 1.0.
- Research: Klapuri (ISMIR 2006) harmonic summation with iterative estimate-and-cancel. For LH-BEW-11 enough: "second fundamental with notable salience after removing the first?", limited to reachable string pairs (M3).
- Licence: Essentia `MultiPitchKlapuri` is AGPL → paper only.

### 9. Time-stretch with one resolution (L, least benefit)
- Already Laroche-Dolson phase locking and phase reset only in transient bins (`stretch/src/lib.rs`, `vocoder.rs`, `onset.rs`). Single window size; `Resolution::Fine` 8192 samples costs 133 ms more latency (Standard 133, Fine 267 ms; since R9, #200: 96 and 192 ms) and softer attacks (`lib.rs:41-48`).
- Research/practice: Průša & Holighaus "Phase Vocoder Done Right" (RTPGHI, 2022); Signalsmith Stretch (MIT, C++) as reading model (Rubber Band is GPL); multi-resolution (long window low bins, short high bins).
- Gain: B0 clean at 50 % without 8192 latency, hard attacks (LH-WIE-01).

### Sources
- Fonseca & Tavares: https://sol.sbc.org.br/index.php/sbcm/article/view/10433, https://seer.ufrgs.br/index.php/rita/article/view/RITA_VOL27_NR4_79
- Derrien DAFx-14: https://www.dafx14.fau.de/papers/dafx14_olivier_derrien_a_very_low_latency_pitch_.pdf
- Benetos, Klapuri & Dixon 2012: https://webspace.eecs.qmul.ac.uk/s.e.dixon/pub/2012/Benetos-Klapuri-Dixon-EUSIPCO2012a.pdf
- Wang, Ewert & Dixon 2017: https://webspace.eecs.qmul.ac.uk/s.e.dixon/pub/2017/WangEwertDixon-TASLP2017.pdf
- Adriaensen DLL: http://www.kokkinizita.net/papers/usingdll.pdf
- Repp & Su 2013: https://link.springer.com/article/10.3758/s13423-012-0371-2
- pYIN: http://matthiasmauch.de/_pdf/mauch_pyin_2014.pdf
- Abeßer 2010: https://publica.fraunhofer.de/entities/publication/34571752-4e2c-46fe-91de-f868ddf9e374
- IDMT-SMT-Bass: https://zenodo.org/record/7188892
- Abeßer string detection 2012: https://publica.fraunhofer.de/handle/publica/378743
- Kehling DAFx-14: https://www.dafx14.fau.de/papers/dafx14_christian_kehling_automatic_tablature_trans.pdf
- Klapuri ISMIR 2006: https://archives.ismir.net/ismir2006/paper/000125.pdf
- Průša & Holighaus: https://arxiv.org/abs/2202.07382
- Signalsmith Stretch: https://signalsmith-audio.co.uk/code/stretch
