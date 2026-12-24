# QA-Runde 3 (Nachspiel), Kontra, 24.12.2026, Stand 9254e8dc

Neue Testpersonen spielten die Aufgaben der Runden 1 und 2 nach, deren Funde behoben sind: Lea T1 bis T3,
Jens J1 bis J5, Mira M1 bis M4, Thomas TH1 bis TH5. Die freien Aufgaben und M5 entfielen. Vier
Personas statt drei, weil es das Nachspiel zweier Runden ist. Eingang wie in
Runde 1 und 2: Aufnahmen, kein echter Bass.

## Kurz

Die behobenen Funde sind im Wesentlichen weg: Noten und Tabs bleiben groß, F♯, Triole und Fingersätze
stehen richtig auf dem Blatt. Zwei haben Reste (Q2-02 in der Notenliste, Q2-19 beim Ordner). Am meisten
stören neu die mitgezählten Pausen, stehenbleibende Erklärungen und das Kästchen „nicht gehört“.

## Die wichtigsten Funde

- **Q3-01** (mittel): Pausen zählen als Übungszeit.
- **Q3-02** (mittel): Die Notenliste schreibt G♭, das Blatt F♯.
- **Q3-03** (mittel): Die Erklärung hinter „?“ bleibt stehen und verdeckt den Inhalt.
- **Q3-04** (mittel): Das Kästchen „nicht gehört“ versteht niemand.
- **Q3-05** (mittel): Saiten mit wenigen Noten fehlen in der Auswertung ohne Hinweis.
- **Q3-06** (mittel): Schleifen und Zieltempo aus einem Paket sind schwer zu finden.
- **Q3-07** (mittel): Alter Trefferwert neben neuem Tempo.
- **Q3-08** (mittel): Ohne Signal wird gewertet und gebremst.
- **Q3-09** (mittel): Das Stimmgerät sagt zwei Dinge zugleich.

## Aufgaben

| Aufgabe | Persona | Ausgang |
|---|---|---|
| T1 Einrichten | Lea | erreicht |
| T2 Erste Lektion | Lea | erreicht |
| T3 Leichtes Stück | Lea | erreicht |
| J1 Lieder holen | Jens | erreicht |
| J2 Mit der Originalaufnahme spielen | Jens | erreicht |
| J3 Refrain üben | Jens | mit Umweg (Tempo nicht eintippbar) |
| J4 Lieder für die Probe ordnen | Jens | mit Umweg (zurück nur über die Bibliothek) |
| J5 Finden, was noch Arbeit braucht | Jens | erreicht |
| M1 Fünfsaiter einrichten | Mira | erreicht (H0, +15 Cent) |
| M2 Arrangement lesen | Mira | mit Umweg (Takt 9 bis 16 erst im Durchlauf) |
| M3 Nur mit der Tastatur | Mira | erreicht |
| M4 Zu früh oder zu spät | Mira | erreicht (20 ms zu spät, so war die Aufnahme) |
| TH1 Eigene Übung prüfen | Thomas | erreicht; sieht aus wie geschrieben |
| TH2 Groß zeigen, langsam vorspielen | Thomas | mit Umweg (Tempo nicht eintippbar) |
| TH3 Neue Übung in a-Moll | Thomas | nicht gefunden (selbst schreiben fehlt); mitgelieferte genommen |
| TH4 Als Datei mitgeben | Thomas | erreicht |
| TH5 Emres Datei verstehen | Thomas | teilweise: Inhalt erkannt, Emres Schleifen und Zieltempo nicht gefunden |

## Funde

Belege liegen unter `~/.cache/claude/kontra-qa/nachspiel/`; „p1“ ist die Nachprüfung. Funde ohne „nachgestellt“
sind am Bild, am Protokoll oder an den gespeicherten Daten geprüft, nicht neu gespielt; deshalb
bekommt jeder gewählte Fehler zuerst einen Test, der ihn zeigt.

### Q3-01 Pausen zählen als Übungszeit
- **Art, Stufe:** Fehler, mittel. **Wo:** J5.
- **Gesehen:** Jens spielte rund anderthalb Minuten; Kontra zeigt „4 min geübt“. Die Zeit läuft vom Start bis zum Verlassen des Stücks, auch in der Pause.
- **Erwartet:** Nur die gespielte Zeit.
- **Beleg:** jens/038, `actions.log` 13:35 bis 13:38; Code: `crates/appcore/src/progress.rs`, `practice_s`.
- **Status:** offen.

### Q3-02 Die Notenliste schreibt G♭, das Blatt F♯
- **Art, Stufe:** Fehler, mittel. **Wo:** M4.
- **Gesehen:** Im Blatt stehen F♯ und C♯, in „Alle Noten“ der Auswertung G♭ und D♭. Rest von Q2-02.
- **Erwartet:** Überall derselbe Name.
- **Beleg:** mira/043, 044.
- **Status:** offen.

### Q3-03 Die Erklärung hinter „?“ bleibt stehen
- **Art, Stufe:** Fehler, mittel. **Wo:** T1, T3, M3.
- **Gesehen:** Nach einem Klick auf „?“ und „Zurück“ liegt der Text über dem Ton im Stimmgerät oder über der Überschrift, bis man woanders klickt. Auch im Durchlauf bleibt er stehen.
- **Erwartet:** Der Text geht weg, wenn die Maus weg ist.
- **Beleg:** lea/011, 041; mira/034; nachgestellt p1/008, 016.
- **Status:** offen.

### Q3-04 Das Kästchen „nicht gehört“ versteht niemand
- **Art, Stufe:** unverständlich, mittel. **Wo:** T3, M3, TH2.
- **Gesehen:** Mira, Thomas und Lea lesen das gestrichelte Kästchen als fehlendes Schriftzeichen. Eine Legende gibt es auf der Seite nicht.
- **Erwartet:** Ein verständliches Zeichen oder eine kurze Legende.
- **Beleg:** mira/049, thomas/016, lea/042.
- **Status:** offen.

### Q3-05 Saiten mit wenigen Noten fehlen in den Werten je Saite, ohne ein Wort
- **Art, Stufe:** unverständlich, mittel. **Wo:** M4.
- **Gesehen:** Zeilen gibt es für E, A und D, nicht für H und G. Unter acht Noten sagt Kontra nichts, und das steht nirgends. Mira ging es um die H-Saite.
- **Erwartet:** Eine Zeile wie „H-Saite: zu wenige Noten“ für jede solche Saite.
- **Beleg:** mira/041.
- **Status:** offen.

### Q3-06 Schleifen und Zieltempo aus einem Paket sind schwer zu finden
- **Art, Stufe:** unverständlich, mittel. **Wo:** TH5.
- **Gesehen:** Die Meldung sagt „2 Loops und Zieltempo 70 % sind übernommen“. Beides steht in der Werkstatt hinter „Mehr Einstellungen“; Thomas fand es nicht. Markiert ist dort Takt 1 bis 2, die Voreinstellung; er hielt sie für Emres Schleife (die sind Takt 3 bis 4 und 5 bis 7).
- **Erwartet:** Die Meldung sagt, wo, oder führt hin.
- **Beleg:** thomas/041; nachgestellt p1/013.
- **Status:** offen.

### Q3-07 Alter Trefferwert neben neuem Tempo
- **Art, Stufe:** Fehler, mittel. **Wo:** J3.
- **Gesehen:** Nach dem Verstellen steht „Durchlauf 2: 6 % Treffer · Tempo 90 %“. Gespielt wurde mit 55 bis 60 %.
- **Erwartet:** Das Ergebnis steht mit seinem Tempo da.
- **Beleg:** jens/029.
- **Status:** offen.

### Q3-08 Ohne Signal wird gewertet und gebremst
- **Art, Stufe:** Reibung, mittel. **Wo:** J3.
- **Gesehen:** Kontra meldet „Kein Signal“ und senkt zugleich das Tempo von 60 auf 55 %; die Liedkarte wird für die Takte schlecht.
- **Erwartet:** Ohne Signal keine Wertung.
- **Beleg:** jens/026, 037.
- **Status:** offen.

### Q3-09 Das Stimmgerät sagt zwei Dinge zugleich
- **Art, Stufe:** unverständlich, mittel. **Wo:** M1.
- **Gesehen:** Oben: „Das klingt nach einer anderen Saite“, unten: „etwas tiefer drehen (Wirbel lockern)“. Wer dem unteren folgt, verstimmt die Saite.
- **Erwartet:** Bei falscher Saite kein Rat zum Drehen.
- **Beleg:** in der Nachprüfung gesehen, p1/014; Mira sah nur den Drehhinweis (015).
- **Status:** offen.

### Q3-11 Die leichtere Fassung gilt als ganzes Stück
- **Art, Stufe:** greift nicht ineinander, niedrig. **Wo:** T3.
- **Gesehen:** „Ganzes Stück: bestes Ergebnis 13 %“ stammt aus dem Lauf mit 75 % der Noten.
- **Erwartet:** Der Fortschritt nennt die leichtere Fassung.
- **Beleg:** lea/047, 050.
- **Status:** offen.

### Q3-12 Minuten im Text und im Diagramm passen nicht
- **Art, Stufe:** kosmetisch, niedrig. **Wo:** T3.
- **Gesehen:** 88 Sekunden: im Text „1 min“, der Balken steht bei knapp anderthalb.
- **Erwartet:** Gleich gerundet.
- **Beleg:** lea/049, 050.
- **Status:** offen.

### Q3-13 Speichern ohne Vorschlag für den Namen
- **Art, Stufe:** Reibung, niedrig. **Wo:** TH4, J5.
- **Gesehen:** Beim Paket und beim Bericht ist der Dateiname leer.
- **Erwartet:** Der Titel des Stücks steht schon da.
- **Beleg:** thomas/037, jens/039.
- **Status:** offen.

### Q3-14 „Ordner hinzufügen“ öffnet beim ersten Mal im leeren Ordner „Musik“
- **Art, Stufe:** Reibung, niedrig. **Wo:** J1.
- **Gesehen:** Rest von Q2-19. Sobald ein Stück gespielt ist, nimmt der Dialog dessen Ordner; vorher „Musik“.
- **Erwartet:** Beim ersten Mal „Downloads“, wenn dort Lieder liegen.
- **Beleg:** jens/005.
- **Status:** offen.

### Q3-15 In der Setliste geht es nur vorwärts
- **Art, Stufe:** Reibung, niedrig. **Wo:** J4.
- **Gesehen:** Es gibt „Nächstes“, aber kein „Vorheriges“.
- **Erwartet:** Beides.
- **Beleg:** jens/036, 037.
- **Status:** offen.

### Q3-16 Setliste: 155 Stücke ohne Suche
- **Art, Stufe:** Reibung, niedrig. **Wo:** J4.
- **Gesehen:** „Stück hinzufügen …“ zeigt alle Stücke alphabetisch, die eigenen zwischen den Übungen.
- **Erwartet:** Eigene zuerst oder ein Suchfeld.
- **Beleg:** jens/033.
- **Status:** offen.

### Q3-17 Notenblatt lässt sich vorher nicht ganz lesen
- **Art, Stufe:** fehlt in der Oberfläche, niedrig. **Wo:** M2.
- **Gesehen:** Im Stand sieht Mira Takt 1 bis 8; ziehen, Pfeiltasten und die Tastenübersicht halfen nicht. Darunter ist Platz.
- **Erwartet:** Blättern oder mehr Zeilen.
- **Beleg:** mira/024 bis 030.
- **Status:** offen.

### Q3-18 Zwei Prozentwerte für dieselbe Schleife
- **Art, Stufe:** unverständlich, niedrig. **Wo:** J5.
- **Gesehen:** Werkstatt: 6 % (Durchlauf 2), Fortschritt: „bestes Ergebnis 5 %“ (Mittel über alle Durchläufe).
- **Erwartet:** Das beste ist mindestens das gezeigte.
- **Beleg:** jens/027, 038.
- **Status:** offen.

## Schon in Entscheidungsrunde 25 gefragt

Tempo eintippen und Schläge je Minute (Jens, Mira, Thomas), eigene Übungen schreiben (Thomas), Moll und Länge
in Takten (Thomas), Hertz im Stimmgerät (Mira), Herkunft „Download“ (Thomas), das nächste Lied öffnet in der
Werkstatt (Jens erwartete wieder das ganze Lied).

## Nicht bestätigt

- Der Hinweis zu „Werkstatt“ ist links abgeschnitten (Thomas): im Bild 041 klar zu sehen, aber nicht
  nachgestellt; in „Tab-Lane“ (p1/012) und „Noten + Tab“ (p2/002) war er ganz zu lesen. Ursache offen.
- Hinweis zur Laptop-Buchse bei gewähltem Interface (Lea): kommt vermutlich von der Startoption der Testumgebung.
- Q3-10, Akkordsymbole rutschen nach rechts (Mira): zurückgezogen. In der Testdatei steht E7 auf „4 und“;
  Kontra zeigt es dort.
- Zeiger und Zahl im Stimmgerät passen kurz nicht zusammen (Mira, Lea): der Zeiger war wohl noch in Bewegung.

## Nicht getestet

Klang, Latenzmessung, Warten-Modus, Gehör, Griffbrett-Quiz, Kurse außer Lektion 1, Öffnen des Pakets auf einem
zweiten Rechner.

## Vorfälle (Testumgebung)

- Leas Sitzung fehlte ein Suchpfad für Python; die Testperson behalf sich im eigenen Ordner.
- Miras Testdatei setzt Akkorde zwischen die Schläge („3 und“, „4 und“).
- `qactl.py click` wartet rund 15 Sekunden, wenn die Maus schon an der Stelle steht.
