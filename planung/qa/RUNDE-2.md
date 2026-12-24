# QA-Runde 2, Kontra, 23.12.2026, Stand fa6f567e

Stand: lokal zusammengeführt (nicht gepusht) aus `main` (`2f30a602`), #439, #440, #442 und #443; diese PRs
waren beim Lauf noch nicht gemergt. Drei Personas (P2 Jens, P3 Mira, P4 Thomas), je sechs Aufgaben.
Eingang: je eine berechnete Aufnahme, die einmal abläuft und nur zu einem Stück passt; kein echter Bass.

## Kurz

Alle drei kommen ans Ziel, vier der achtzehn Aufgaben mit Umweg; eine eigene Übung schreiben kann
Thomas nicht. Am meisten stört, dass Noten und Tabs beim Üben eines Abschnitts winzig werden oder
verschwinden. Danach kommt das Notenbild: geschriebene Kreuze werden zu Been, Triolen zu
Sechzehnteln, Fingersätze fehlen.

## Die wichtigsten Funde

- **Q2-01** (hoch): Beim Üben eines Abschnitts bleiben für Tabs und Noten nur ein paar Millimeter.
- **Q2-02** (hoch): Ein geschriebenes F♯ steht als G♭ auf dem Notenblatt.
- **Q2-03** (mittel): Eine Achteltriole sieht aus wie Sechzehntel.
- **Q2-04** (mittel): Der Fortschritt nennt ein Tempo, das nie gespielt wurde.
- **Q2-05** (mittel): Der Knopf zeigt „Durchlauf“, obwohl die Werkstatt läuft.
- **Q2-06** (mittel): Die gewählten Takte sind vor dem Abspielen nicht im Bild.
- **Q2-07** (mittel): Die Setliste bietet nur Lieder an, die schon einmal offen waren.
- **Q2-08** (mittel): Das nächste Lied öffnet in der Werkstatt mit Takt 1 bis 2.
- **Q2-10** (mittel): Eine kaputte Datei sieht in der Bibliothek aus wie ein Lied.
- **Q2-11** (mittel): Geschriebene Fingersätze fehlen ohne Hinweis.

## Aufgaben

| Aufgabe | Persona | Ausgang |
|---|---|---|
| J1 Lieder aus „Downloads“ holen | Jens | erreicht |
| J2 Ein Lied mit der Originalaufnahme durchspielen | Jens | erreicht |
| J3 Den Refrain langsamer üben und wieder schneller werden | Jens | mit Umweg (Tempo nicht eintippbar) |
| J4 Lieder für die Probe ordnen und wechseln | Jens | mit Umweg (jedes Lied erst öffnen) |
| J5 Finden, was noch Arbeit braucht | Jens | erreicht |
| J6 Frei | Jens | Schleife gemerkt, Ansicht „Tabulatur“ |
| M1 Fünfsaiter einrichten, tiefste Saite prüfen | Mira | erreicht (H0, +15 Cent) |
| M2 Eigenes Arrangement nach Noten lesen | Mira | erreicht; Noten stimmen nicht überall |
| M3 Nur mit der Tastatur spielen | Mira | erreicht |
| M4 Zu früh oder zu spät, in Zahlen | Mira | erreicht (20 ms zu spät, so war die Aufnahme) |
| M5 Material für Walking Bass über II-V-I | Mira | erreicht |
| M6 Frei | Mira | Stimmgerät, Werkstatt, Fortschritt, Bericht |
| TH1 Eigene Übung holen und prüfen | Thomas | erreicht; sieht nicht ganz aus wie geschrieben |
| TH2 Groß zeigen, langsam vorspielen | Thomas | erreicht |
| TH3 Neue Übung in a-Moll bauen | Thomas | mit Umweg (mitgelieferte genommen; selbst schreiben: fehlt) |
| TH4 Übung als Datei mitgeben | Thomas | mit Umweg (erste Datei ohne Endung) |
| TH5 Emres Datei verstehen | Thomas | erreicht |
| TH6 Frei | Thomas | Paket gespeichert und wieder geöffnet |

## Funde

Bilder unter `~/.cache/claude/kontra-qa/runde-2/` in der Cloud-Sitzung: `<person>/shot-<nr>.png`,
Nachprüfung `jenz/`, `nach/mira/`, `nach/thomas/` mit denselben Nummern. Alle Funde sind in einer
frischen Sitzung nachgeprüft, wo nichts anderes steht. Auswahl: alle (Eigentümer, 24.12.2026).

### Q2-01 Beim Üben eines Abschnitts werden Tabs und Noten winzig
- **Art, Stufe:** Reibung, hoch. **Wo:** J3, J4, M6, TH5.
- **Getan:** Schleife gesetzt bzw. in der Werkstatt „Mehr Einstellungen“ geöffnet.
- **Gesehen:** 1600×900: Tab-Spur rund 80 Pixel hoch. Mit einer Meldung unten ein einziger Strich.
  1366×800: die tiefe H-Note unten abgeschnitten. 1280×720: gar keine Noten („Für die Noten ist
  das Fenster zu niedrig“). Beim Spielen bleibt darüber eine große leere Fläche.
- **Erwartet:** Vom Hocker aus lesbar, mit dem Bass in der Hand.
- **Beleg:** jens/020, 024, 040, 047; mira/038; thomas/037.
- **Einordnung:** Noten und Tabs bekommen, was Bedienzeilen und Griffbrett übrig lassen, ohne
  Mindesthöhe. Die leere Fläche ist Absicht (12.11., damit die Noten nicht springen).
- **Status:** behoben (#446).

### Q2-02 Geschriebenes F♯ steht als G♭ da
- **Art, Stufe:** Fehler, hoch. **Wo:** M2. LH-BIB-03, LH-ANZ-03.
- **Gesehen:** In F-Dur: F♯ über F♯dim7 und D7 als G♭ (Takte 4, 8, 14), C♯ über A7 und C7 als D♭
  (Takte 13, 15).
- **Erwartet:** Die Vorzeichen aus der Datei.
- **Beleg:** mira/014, 017, 019, 037.
- **Einordnung:** Der Import behält nur die Tonhöhe; das Notenbild rät die Schreibweise neu.
- **Status:** Kontra-Seite behoben (#449); gezeichnet wird es mit shrippen/Kante#362, sobald Kontra
  dessen Fassung übernimmt.

### Q2-03 Eine Achteltriole sieht aus wie Sechzehntel
- **Art, Stufe:** Fehler, mittel. **Wo:** M2, Takt 6.
- **Gesehen:** Doppelter Balken, keine „3“; der Takt geht beim Lesen nicht auf.
- **Beleg:** mira/014. **Einordnung:** Kontra rundet Längen auf Sechzehntel; Kante könnte Triolen zeichnen.
- **Status:** behoben in den Noten (#449); in der Tabulatur mit shrippen/Kante#362, sobald Kontra
  dessen Fassung übernimmt.

### Q2-04 Der Fortschritt nennt ein Tempo, das nie gespielt wurde
- **Art, Stufe:** Fehler, mittel. **Wo:** M3, M6.
- **Getan:** Bei 100 % gespielt, nach wenigen Takten pausiert, in der Pause auf 105 %, zum Anfang.
- **Gesehen:** „bis 105 % Tempo sicher“, „Ganzes Stück: bestes Ergebnis 100 % bei 105 % Tempo“.
- **Erwartet:** 100 % Tempo; ein Abbruch ist kein ganzes Stück.
- **Beleg:** mira/024 bis 026, 039. **Einordnung:** Ein abgebrochener Lauf bekommt das Tempo beim
  Beenden, und „ganzes Stück“ heißt nur „ohne Schleife“.
- **Status:** behoben (#450).

### Q2-05 „Durchlauf“ leuchtet, obwohl die Werkstatt läuft
- **Art, Stufe:** Fehler, mittel. **Wo:** J3, beim Nachprüfen gefunden, nicht von Jens.
- **Getan:** „Durchlauf“ gewählt, gespielt, nach der Auswertung über der Liedkarte Takte gezogen.
- **Gesehen:** Schleife, Zieltempo und Bausteine der Werkstatt sind da, markiert ist „Durchlauf“.
- **Beleg:** jens/020, 022, 024; jenz/020. **Einordnung:** nach einem Klick folgt die Markierung
  dem Modus vermutlich nicht mehr.
- **Status:** behoben (#446).

### Q2-06 Die gewählten Takte sind nicht im Bild
- **Art, Stufe:** Reibung, mittel. **Wo:** J3, TH3, TH5.
- **Gesehen:** Nach dem Wählen von Takt 9 bis 12 oder der Schleife „Takte 5–7“ zeigt die Ansicht
  weiter Takt 1. Nach einem ganzen Durchlauf wählt die Werkstatt „Takte 8 bis 8“.
- **Beleg:** jens/020, 047; thomas/022, 037. **Einordnung:** Die Auswahl setzt nur die Grenzen; erst
  Abspielen springt hin.
- **Status:** behoben (#450).

### Q2-07 Die Setliste kennt nicht alle Lieder
- **Art, Stufe:** greift nicht ineinander, mittel. **Wo:** J4. Journey J-B1.
- **Gesehen:** „Stück hinzufügen“ bietet nur schon geöffnete Lieder an, auch solche, die schon in der
  Liste sind. Im Menü „…“ eines Lieds fehlt die Setliste.
- **Beleg:** jens/030, 032, 035. **Einordnung:** Lieder aus einem verknüpften Ordner fehlen, bis
  sie einmal offen waren.
- **Status:** behoben (#447).

### Q2-08 Das nächste Lied öffnet in der Werkstatt
- **Art, Stufe:** Reibung, mittel. **Wo:** J4.
- **Gesehen:** Nach dem Üben des Refrains öffnet das nächste Lied in der Werkstatt, Takt 1 bis 2,
  „Abschnitt wiederholen“ an. Zurück beim ersten steht auch dort 1 bis 2 statt 9 bis 12.
- **Beleg:** jens/033, 038, 040, 041. **Einordnung:** Dass der Modus bleibt, ist beschlossen
  (Runde 12); die Takte gehen dabei verloren.
- **Status:** behoben (#450): Jedes Lied merkt sich seine Takte; der Modus bleibt (Eigentümer, Runde
  12).

### Q2-09 Dieselbe Saite heißt H und B
- **Art, Stufe:** unverständlich, mittel. **Wo:** M1, M2, M5.
- **Gesehen:** Stimmgerät „H0“, Griffbrett und Tabs „B“. Akkord „Bm7♭5“ meint H, der Titel „II-V-I in
  B“ meint B♭, darunter steht „B♭maj7“.
- **Beleg:** mira/012, 014, 034, 035. **Einordnung:** Die Regel (deutsch H und B) gibt es; Saitennamen
  und Akkorde halten sie nicht ein.
- **Status:** behoben (#448).

### Q2-10 Eine kaputte Datei sieht aus wie ein Lied
- **Art, Stufe:** unverständlich, mittel. **Wo:** J1, J4. LH-BIB-05.
- **Gesehen:** Das beschädigte Guitar-Pro-Lied steht mit Tempo „—“ in der Liste; erst beim Öffnen
  kommt die Meldung.
- **Beleg:** jens/010, 039.
- **Status:** behoben (#447).

### Q2-11 Fingersätze fehlen
- **Art, Stufe:** fehlt in der Oberfläche, mittel. **Wo:** TH1.
- **Gesehen:** Keine der geschriebenen Fingerziffern, kein Hinweis.
- **Beleg:** thomas/006 bis 014. **Einordnung:** Der Import liest sie nicht. Den gezeigten
  „Zeigefinger am 2. Bund“ rechnet Kontra selbst aus.
- **Status:** Kontra-Seite behoben (#449); gezeichnet wird es mit shrippen/Kante#362, sobald Kontra
  dessen Fassung übernimmt.

### Q2-12 „h“ und „p“ stehen hinter dem Zielton
- **Art, Stufe:** unverständlich, mittel. **Wo:** TH1.
- **Gesehen:** „2 — 0 p“ statt „2 p 0“; „0 — 2 h — 3“ liest sich als Hammer-on von 2 nach 3, geschrieben
  ist er von 0 nach 2. In den Noten fehlen die Bögen.
- **Beleg:** thomas/008, 010.
- **Status:** Kontra-Seite behoben (#449); gezeichnet wird es mit shrippen/Kante#362, sobald Kontra
  dessen Fassung übernimmt.

### Q2-13 Trefferzeichen verdecken „h“ und „sl“
- **Art, Stufe:** unverständlich, niedrig. **Wo:** TH2.
- **Gesehen:** In der Präsentation liegen gestrichelte, durchgestrichene Kästchen über den Zeichen,
  ohne Erklärung.
- **Beleg:** thomas/012, 013. **Einordnung:** Sie heißen „Technik nicht gehört“; die
  Zeichenerklärung ist in der Präsentation ausgeblendet.
- **Status:** offen, bis Kontra shrippen/Kante#362 übernimmt.

### Q2-14 Die Auswertung widerspricht sich
- **Art, Stufe:** unverständlich, mittel. **Wo:** J2, M4.
- **Gesehen:** „Solide: nichts sticht heraus“ über „Schwierigste Stelle üben (Takte 10–11)“.
  „16 von 59 Noten“ neben „83 von 99“ ohne Erklärung. Cent je Saite, darunter „Saiten erkennt Kontra
  mit diesem Instrument noch nicht“. „Die gemessene Latenz“, obwohl nie gemessen wurde.
- **Beleg:** jens/019; mira/021. **Einordnung:** Jede Zeile stimmt für sich, sie wissen nichts
  voneinander.
- **Status:** behoben (#450).

### Q2-15 Englische Knöpfe
- **Art, Stufe:** Fehler, mittel. **Wo:** J1, J4, TH3. LH-ALL-01.
- **Gesehen:** „Cancel“ und „Close“ in Kontras eigenen Fenstern.
- **Beleg:** jens/009, 027; thomas/016, 019. **Einordnung:** Kontra lädt die Übersetzungen von Qt
  nicht. Im Flatpak nicht geprüft.
- **Status:** behoben (#447).

### Q2-16 Paket ohne Endung
- **Art, Stufe:** Fehler, niedrig. **Wo:** TH4.
- **Gesehen:** Kein Namensvorschlag; die Datei hieß „Emre - a-Moll Viertel“ ohne `.kontra` und fehlte
  danach beim Öffnen.
- **Beleg:** thomas/030 bis 033. **Einordnung:** Nur, wenn im Ordnerpfad ein Punkt vorkommt
  (nachgestellt mit und ohne), und im Dateifenster von Qt, das Kontra in Testsitzungen erzwingt. Das
  Fenster von KDE ist nicht geprüft (#420). Der Bericht schlägt ebenfalls keinen Namen vor.
- **Status:** behoben (#447).

### Q2-17 Meldungen bleiben stehen
- **Art, Stufe:** Reibung, niedrig. **Wo:** J4, TH6.
- **Gesehen:** Die Meldung zu einem Lied steht noch beim nächsten Lied und auf anderen Seiten.
- **Beleg:** jens/040; thomas/038, 044.
- **Status:** behoben (#446).

### Q2-18 „Als Wunsch …“ verwirft die Auswahl
- **Art, Stufe:** Reibung, niedrig. **Wo:** TH3.
- **Gesehen:** Ohne Anbieter bleiben „Anbieter einrichten …“ und „Close“; danach ist auch der Generator zu,
  die Auswahl weg.
- **Beleg:** thomas/018 bis 020.
- **Status:** behoben (#447).

### Q2-19 „Backing-Track …“ öffnet im leeren Ordner „Musik“
- **Art, Stufe:** Reibung, niedrig. **Wo:** J2.
- **Erwartet:** Der Ordner, in dem das Lied liegt. Ebenso „Ordner hinzufügen“.
- **Beleg:** jens/007, 012.
- **Status:** behoben (#446, #447).

### Q2-20 Kleine Zeichen am Beamer
- **Art, Stufe:** Reibung, niedrig. **Wo:** TH2. LH-ANZ-09.
- **Gesehen:** „h“, „p“, „sl“, Taktzahlen und Saitennamen sind aus der letzten Reihe nicht lesbar;
  zwischen Noten und Tab ist viel Platz.
- **Beleg:** thomas/010, 011.
- **Status:** behoben (#446).

### Q2-21 Tote Noten und Ghost Notes sehen in den Noten normal aus
- **Art, Stufe:** kosmetisch, niedrig. **Wo:** TH1.
- **Erwartet:** Kreuz als Notenkopf, Klammern um den Kopf. Heute steht das Zeichen nur weit darüber.
- **Beleg:** thomas/013.
- **Status:** offen, bis Kontra shrippen/Kante#362 übernimmt.

## Entscheidungen

Kein Fehler, sondern Fragen an den Eigentümer: eigene Übungen schreiben; Schläge je Minute (BPM) beim
Üben; Hertz im Stimmgerät; „Swing“ über den Noten; Moll und Länge in Takten beim Generieren; Tempo
eintippen; Herkunft „Download“ für selbst geöffnete Dateien aus dem Ordner „Downloads“.

## Nicht bestätigt

- Tasten direkt nach dem Schließen eines Fensters ohne Wirkung (Mira): vermutlich zu schnelle Eingabe.

## Nicht getestet

Klang, Warten-Modus, Gehör, Griffbrett-Quiz, Kurse, Transponieren, „Ohne Hilfe prüfen“, Bausteine,
Umsortieren der Setliste, Downloads aus dem Netz, zweiter Rechner beim Weitergeben.

## Vorfälle (Testumgebung)

- Beim Nachspielen stürzte Kontra ab: Klick auf „Documents“ in dem Dateifenster, das Qt selbst
  mitbringt; der Absturz liegt in Qt (`updateSelectedFile`). Kontra erzwingt
  dieses Fenster in Testsitzungen; sonst kommt es nur, wenn das System kein eigenes anbietet.
- Nichts hat die Sitzungen verlassen.
