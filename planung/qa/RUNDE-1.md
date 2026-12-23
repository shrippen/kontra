# QA-Runde 1, Kontra, 23.12.2026, Probelauf

Stand: lokal zusammengeführt (`37719ae1`, nicht gepusht) aus `main` (`faff2f7e`), #382, #383, #384,
#394, #400, #401 und dem neuen Kante (Kante #287). Diese PRs waren beim Lauf noch nicht gemergt.
Eine Persona (P1 Lea), drei Aufgaben. Eingang: eine Aufnahme leerer Saiten, kein echter Bass.

## Kurz

Lea richtet Kontra ein, schließt die erste Lektion ab und spielt ihre erste Übung zu Ende, ohne
stecken zu bleiben. Am schwersten wiegt ein Fehler in der Wertung: Wer beim Einzählen mitzupft,
bekommt die erste Note geschenkt. Am meisten verwirrt die Auswertung: Fachwörter, eine
Zahl, die anderswo anders lautet, und zwei verschiedene Ratschläge.

## Die wichtigsten Funde

1. **Q1-01** (hoch): Mitzupfen beim Einzählen zählt als Treffer der ersten Note.
2. **Q1-02** (mittel): Nach der Wahl des Anschlusses hängt die Einrichtung knapp 2 Sekunden.
3. **Q1-03** (mittel): Haken erscheinen auch für Ausgelassenes.
4. **Q1-04** (mittel): Die Auswertung überfordert eine Anfängerin.
5. **Q1-05** (mittel): Dasselbe Ergebnis heißt einmal 12 %, einmal 13 %.
6. **Q1-06** (mittel): „Zeigefinger am 1. Bund“ bei einer Übung nur mit leerer Saite.
7. **Q1-07** (mittel): Die zweite Aufgabe der Lektion rutscht unbemerkt aus dem Bild.
8. **Q1-08** (mittel): „Anhören“ ist vor dem ersten Versuch gesperrt, ohne Grund zu nennen.

## Aufgaben

| Aufgabe | Persona | Ausgang |
|---|---|---|
| T1 Richte Kontra so ein, dass es deinen Bass hört und du etwas spielen könntest. | Lea | erreicht |
| T2 Lerne das Erste, was man wissen muss, und finde heraus, ob Kontra es sich gemerkt hat. | Lea | mit Umweg (erst „Fortschritt“, dann „Lernen“) |
| T3 Spiel ein leichtes Stück langsamer bis zum Ende; wie gut warst du, was kommt als Nächstes? | Lea | erreicht |

## Funde

Bilder: Lea = `runde-1/lea/shot-<nr>.png`, Nachprüfung = `runde-1/nach*/shot-<nr>.png`, unter
`~/.cache/claude/kontra-qa/` in der Cloud-Sitzung. Status aller Funde: **offen**.

### Q1-01 Mitzupfen beim Einzählen zählt als Treffer
- **Art, Stufe:** Fehler, hoch. **Wo:** T3, beim Nachprüfen gefunden, nicht von Lea.
- **Gesehen:** Die erste Note wird grün mit Haken, während noch „2“ gezählt wird.
- **Erwartet:** Erst ab dem Stück wird gewertet; nur ein leicht verfrühter erster Ton zählt schon.
- **Beleg:** nach/006 bis 009. Ein Testentwurf (vier Schläge mitgezupft) schlägt fehl: ein Treffer und
  drei Extranoten statt nichts.
- **Nachgeprüft:** ja. **Einordnung:** Vor dem Start steht die Stelle fest auf dem Anfang; jeder Ton
  landet deshalb auf der ersten Note.

### Q1-02 Einrichtung hängt nach der Wahl des Anschlusses
- **Art, Stufe:** Reibung, mittel. **Wo:** T1, Schritt 2.
- **Getan:** „Klinke direkt in den Laptop“, gleich danach „Weiter“, dann noch einmal „Weiter“.
- **Gesehen:** Erst passiert nichts, dann ist „Pegel und Stimmen“ übersprungen und abgehakt.
- **Erwartet:** „Weiter“ reagiert sofort.
- **Beleg:** lea/003 bis 005. Gemessen: 1,7 s und 1,9 s bis zum nächsten Schritt.
- **Nachgeprüft:** ja. **Einordnung:** Nach der Wahl richtet Kontra den Eingang neu ein und listet
  Geräte, bevor die Oberfläche weitermacht. Welcher Teil bremst, ist nicht gemessen; #387
  (Geräte im Hintergrund auflisten) kann es ändern. Mit echter Hardware nicht geprüft.

### Q1-03 Haken für Ausgelassenes
- **Art, Stufe:** unverständlich, mittel. **Wo:** T1, T2.
- **Gesehen:** „Latenz“ ohne Messung mit „Weiter“ verlassen: grüner Haken und „Alles bereit.“ Lektion
  mit unbeantworteter Prüffrage über „Fertig“ verlassen: Die Lektion gilt als gelernt.
- **Erwartet:** Ein Haken heißt „geschafft“.
- **Beleg:** lea/004, 009, 016; nach4/003 bis 006.
- **Nachgeprüft:** ja. **Einordnung:** Den Strich für „übersprungen“ gibt es schon, aber nur über
  „Überspringen“.

### Q1-04 Auswertung für eine Anfängerin schwer lesbar
- **Art, Stufe:** unverständlich, mittel. **Wo:** T3.
- **Gesehen:** „im Timing · Streuung ±30 ms · Bünde kommen unter ±25 ms dazu“ unter „12 % getroffen“;
  dazu „Liedkarte“, „Werkstatt“, „E1“. Das „?“ erklärt nur die Streuung. „Langsamer üben“ trotz
  70 %; nach dem Schließen ein anderer Rat („mit weniger Noten?“).
- **Erwartet:** Ein Ergebnis, ein Rat, in Worten, die Lea kennt.
- **Beleg:** lea/029, 030, 033; nach/013.
- **Nachgeprüft:** ja, der zweite Rat nur an Leas Bild. **Einordnung:** Für „Neu am Bass“ zeigt die
  Übungsseite schon weniger; die Auswertung nicht.

### Q1-05 Einmal 12 %, einmal 13 %
- **Art, Stufe:** Fehler, mittel. **Wo:** T3.
- **Gesehen:** 4 von 32: Auswertung und Banner „12 %“, Fortschritt und Start „13 %“.
- **Beleg:** lea/029, 033, 034, 035.
- **Nachgeprüft:** am Code. **Einordnung:** 12,5 % wird an zwei Stellen verschieden gerundet.

### Q1-06 „Zeigefinger am 1. Bund“ bei leerer Saite
- **Art, Stufe:** unverständlich, mittel. **Wo:** T3.
- **Gesehen:** Der Hinweis steht neben dem Griffbrett, obwohl alle Noten „0“ sind. Was „0“ bedeutet,
  sagt die Seite nicht.
- **Beleg:** lea/023, nach/004. **Nachgeprüft:** ja.

### Q1-07 Zweite Aufgabe der Lektion rutscht aus dem Bild
- **Art, Stufe:** Reibung, mittel. **Wo:** T2, „Ausprobieren“.
- **Gesehen:** „Geschafft“ schiebt den Knopf der G-Saite unter den Rand; kein Rollbalken.
  `Bild ab` springt zum nächsten Schritt, statt zu rollen.
- **Beleg:** lea/014 bis 016, nach4/008 bis 010.
- **Nachgeprüft:** ja, `Bild ab` nur an Leas Bild. Das Mausrad rollt die Seite.

### Q1-08 „Anhören“ erst nach dem ersten Versuch
- **Art, Stufe:** unverständlich, mittel. **Wo:** T2, „Ausprobieren“.
- **Gesehen:** grau, ohne Hinweis; nach dem Versuch benutzbar.
- **Erwartet:** Lea will den Ton vorher hören.
- **Beleg:** lea/012 bis 014, nach4/008, 009. **Nachgeprüft:** ja.

### Q1-09 „Fortschritt“ kennt gelernte Lektionen nicht
- **Art, Stufe:** greift nicht ineinander, niedrig. **Wo:** T2.
- **Gesehen:** „Noch keine Übungsläufe“ nach abgeschlossener Lektion.
- **Beleg:** lea/019, nach4/007. **Nachgeprüft:** ja.
- **Einordnung:** Die Seite zählt nur Übungsläufe; der Stand der Lektionen steht unter „Lernen“.

### Q1-10 Zeit zählt nicht in echten Sekunden
- **Art, Stufe:** unverständlich, niedrig. **Wo:** T3.
- **Gesehen:** Bei 70 % bleibt die Dauer 0:27; in 10 Sekunden rückt die Anzeige um 7 vor.
- **Beleg:** lea/027, 028. **Nachgeprüft:** am Code.
- **Einordnung:** Absicht oder nicht ist nicht festgehalten: Gezeigt wird die Stelle im Stück bei 100 %.

### Q1-11 Beschriftungen im Timing-Diagramm überlappen
- **Art, Stufe:** kosmetisch, niedrig. **Wo:** T3.
- **Gesehen:** „0“ und „Mittel −5 ms“ kleben aneinander und liegen auf einem Balken, sehr klein.
- **Beleg:** lea/029, nach/013. **Nachgeprüft:** ja.

## Nicht bestätigt

- **Kein sichtbarer Einzähler** (lea/026): In frischer Sitzung steht 1-2-3-4 groß im Bild
  (nach/005 bis 009). Leas erstes Bild entstand 8 s nach dem Klick, als das Zählen vorbei war.
  Der Start wirkte bei ihr länger; nebenher liefen Tests auf dem Rechner.
- **„Zu leise“ in der Pause zwischen zwei Tönen** (lea/005): nicht nachgestellt.

## Nicht getestet

- Eigene Datei importieren, „Warten“, „Werkstatt“, „Frei spielen“, Griffbrett, Gehör, die übrigen
  Lektionen, Latenzmessung.
- Alles Hörbare: Klick, Begleitung, „Anhören“.
- Echter Bass, echtes Interface, andere Personas.

## Vorfälle (Testumgebung)

Keine.
