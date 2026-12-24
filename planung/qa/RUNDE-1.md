# QA-Runde 1, Kontra, 23.12.2026, Probelauf

Stand: lokal zusammengeführt (`37719ae1`, nicht gepusht) aus `main` (`faff2f7e`), #382, #383, #384,
#392, #394, #400, #401 und dem neuen Kante (Kante #287). Diese PRs waren beim Lauf noch nicht gemergt.
Eine Persona (P1 Lea), drei Aufgaben. Eingang: eine Aufnahme leerer Saiten, kein echter Bass.

## Kurz

Lea richtet Kontra ein, schließt die erste Lektion ab und spielt ihre erste Übung zu Ende, ohne
stecken zu bleiben. Am schwersten wiegt ein Fehler in der Wertung: Wer beim Einzählen mitzupft,
bekommt die erste Note geschenkt. Am meisten verwirrt die Auswertung: Fachwörter, eine
Zahl, die anderswo anders lautet, und zwei verschiedene Ratschläge.

## Die wichtigsten Funde

- **Q1-01** (hoch): Mitzupfen beim Einzählen zählt als Treffer der ersten Note.
- **Q1-03** (mittel): Haken erscheinen auch für Ausgelassenes.
- **Q1-04** (mittel): Die Auswertung überfordert eine Anfängerin.
- **Q1-05** (mittel): Dasselbe Ergebnis heißt einmal 12 %, einmal 13 %.
- **Q1-06** (mittel): „Zeigefinger am 1. Bund“ bei einer Übung nur mit leerer Saite.
- **Q1-07** (mittel): Die zweite Aufgabe der Lektion rutscht unbemerkt aus dem Bild.
- **Q1-08** (mittel): „Anhören“ ist vor dem ersten Versuch gesperrt, ohne Grund zu nennen.

## Aufgaben

| Aufgabe | Persona | Ausgang |
|---|---|---|
| T1 Richte Kontra so ein, dass es deinen Bass hört und du etwas spielen könntest. | Lea | erreicht |
| T2 Lerne das Erste, was man wissen muss, und finde heraus, ob Kontra es sich gemerkt hat. | Lea | mit Umweg (erst „Fortschritt“, dann „Lernen“) |
| T3 Spiel ein leichtes Stück langsamer bis zum Ende; wie gut warst du, was kommt als Nächstes? | Lea | erreicht |

## Funde

Bilder: Lea = `runde-1/lea/shot-<nr>.png`, Nachprüfung = `runde-1/nach*/shot-<nr>.png`, unter
`~/.cache/claude/kontra-qa/` in der Cloud-Sitzung. Status: Q1-01 und Q1-03 bis Q1-08 vom
Eigentümer am 23.12.2026 gewählt und behoben (#410), Q1-09 bis Q1-11 danach (#411).
Q1-02 steht unter „Nicht bestätigt“.

### Q1-01 Mitzupfen beim Einzählen zählt als Treffer
- **Art, Stufe:** Fehler, hoch. **Wo:** T3, beim Nachprüfen gefunden, nicht von Lea.
- **Getan:** Übung auf 70 % abgespielt; die Saite klang schon beim Einzählen.
- **Gesehen:** Die erste Note wird grün mit Haken, während noch „2“ gezählt wird.
- **Erwartet:** Erst ab dem Stück wird gewertet; nur ein leicht verfrühter erster Ton zählt schon.
- **Beleg:** nach/006 bis 009. Ein Testentwurf (vier Schläge mitgezupft) schlägt fehl: ein Treffer und
  drei Extranoten statt nichts.
- **Nachgeprüft:** ja. **Einordnung:** Vor dem Start steht die Stelle fest auf dem Anfang; jeder Ton
  landet deshalb auf der ersten Note.
- **Status:** behoben (#410).

### Q1-03 Haken für Ausgelassenes
- **Art, Stufe:** unverständlich, mittel. **Wo:** T1, T2.
- **Getan:** „Latenz“ ohne Messung mit „Weiter“ verlassen; eine Lektion mit unbeantworteter
  Prüffrage über „Fertig“ verlassen (beim Nachprüfen, nicht von Lea).
- **Gesehen:** „Latenz“ mit grünem Haken und „Alles bereit.“; die Lektion gilt als gelernt.
- **Erwartet:** Ein Haken heißt „geschafft“.
- **Beleg:** lea/004, 009, 016; nach4/003 bis 006.
- **Nachgeprüft:** ja. **Einordnung:** Den Strich für „übersprungen“ gibt es schon, aber nur über
  „Überspringen“.
- **Status:** behoben (#410).

### Q1-04 Auswertung für eine Anfängerin schwer lesbar
- **Art, Stufe:** unverständlich, mittel. **Wo:** T3.
- **Getan:** Übung zu Ende gespielt, Auswertung gelesen, geschlossen.
- **Gesehen:** „im Timing · Streuung ±30 ms · Bünde kommen unter ±25 ms dazu“ unter „12 % getroffen“;
  dazu „Liedkarte“, „Werkstatt“, „E1“. Das „?“ erklärt nur die Streuung. „Langsamer üben“ trotz
  70 %; nach dem Schließen ein anderer Rat („mit weniger Noten?“).
- **Erwartet:** Ein Ergebnis, ein Rat, in Worten, die Lea kennt.
- **Beleg:** lea/029, 030, 033; nach/013.
- **Nachgeprüft:** ja, der zweite Rat nur an Leas Bild. **Einordnung:** Für „Neu am Bass“ zeigt die
  Übungsseite schon weniger; die Auswertung nicht.
- **Status:** behoben (#410).

### Q1-05 Einmal 12 %, einmal 13 %
- **Art, Stufe:** Fehler, mittel. **Wo:** T3.
- **Getan:** Auswertung geschlossen, „Fortschritt“ und „Start“ geöffnet.
- **Gesehen:** 4 von 32: Auswertung und Banner „12 %“, Fortschritt und Start „13 %“.
- **Erwartet:** überall dieselbe Zahl.
- **Beleg:** lea/029, 033, 034, 035; nach5/038 bis 040.
- **Nachgeprüft:** ja. **Einordnung:** 12,5 % wird an zwei Stellen verschieden gerundet.
- **Status:** behoben (#410).

### Q1-06 „Zeigefinger am 1. Bund“ bei leerer Saite
- **Art, Stufe:** unverständlich, mittel. **Wo:** T3.
- **Getan:** Erste Übung des Einstiegs geöffnet.
- **Gesehen:** Der Hinweis steht neben dem Griffbrett, obwohl alle Noten „0“ sind. Was „0“ bedeutet,
  sagt die Seite nicht.
- **Erwartet:** Kein Griffhinweis, wo nichts zu greifen ist.
- **Beleg:** lea/023, nach/004. **Nachgeprüft:** ja.
- **Status:** behoben (#410).

### Q1-07 Zweite Aufgabe der Lektion rutscht aus dem Bild
- **Art, Stufe:** Reibung, mittel. **Wo:** T2, „Ausprobieren“.
- **Getan:** E-Saite ausprobiert, dann die G-Saite gesucht.
- **Gesehen:** „Geschafft“ schiebt den Knopf der G-Saite unter den Rand; kein Rollbalken.
  `Bild ab` springt zum nächsten Schritt, statt zu rollen.
- **Erwartet:** Die nächste Aufgabe bleibt sichtbar oder die Seite zeigt, dass es weitergeht.
- **Beleg:** lea/014 bis 016, nach4/008 bis 010.
- **Nachgeprüft:** ja, `Bild ab` nur an Leas Bild. Das Mausrad rollt die Seite.
- **Status:** behoben (#410).

### Q1-08 „Anhören“ erst nach dem ersten Versuch
- **Art, Stufe:** unverständlich, mittel. **Wo:** T2, „Ausprobieren“.
- **Getan:** Zeiger auf „Anhören“, bevor etwas ausprobiert war.
- **Gesehen:** grau, ohne Hinweis; nach dem Versuch benutzbar.
- **Erwartet:** Lea will den Ton vorher hören.
- **Beleg:** lea/012 bis 014, nach4/008, 009. **Nachgeprüft:** ja.
- **Status:** behoben (#410).

### Q1-09 „Fortschritt“ kennt gelernte Lektionen nicht
- **Art, Stufe:** greift nicht ineinander, niedrig. **Wo:** T2.
- **Getan:** Nach der Lektion „Fortschritt“ geöffnet.
- **Gesehen:** „Noch keine Übungsläufe“ nach abgeschlossener Lektion.
- **Erwartet:** Dort steht, was sie geschafft hat.
- **Beleg:** lea/019, nach4/007. **Nachgeprüft:** ja.
- **Einordnung:** Die Seite zählt nur Übungsläufe; der Stand der Lektionen steht unter „Lernen“.
- **Status:** behoben (#411).

### Q1-10 Zeit zählt nicht in echten Sekunden
- **Art, Stufe:** unverständlich, niedrig. **Wo:** T3.
- **Getan:** Übung bei 70 % abgespielt.
- **Gesehen:** Bei 70 % bleibt die Dauer 0:27; in 10 Sekunden rückt die Anzeige um 7 vor.
- **Erwartet:** Die Zeit zählt Sekunden.
- **Beleg:** lea/027, 028; nach5/036, 037. **Nachgeprüft:** ja.
- **Einordnung:** Absicht oder nicht ist nicht festgehalten: Gezeigt wird die Stelle im Stück bei 100 %.
- **Status:** behoben (#411).

### Q1-11 Beschriftungen im Timing-Diagramm überlappen
- **Art, Stufe:** kosmetisch, niedrig. **Wo:** T3.
- **Getan:** Auswertung angesehen.
- **Gesehen:** „0“ und „Mittel −5 ms“ kleben aneinander und liegen auf einem Balken, sehr klein.
- **Erwartet:** Jede Beschriftung ist für sich lesbar.
- **Beleg:** lea/029, nach/013. **Nachgeprüft:** ja.
- **Status:** behoben (#411).

## Nachspiel, 23.12.2026, Stand 453242f8

Lea (neue Testperson) hat T1 bis T3 erreicht. Bilder: `runde-1/lea-2/shot-<nr>.png` und `runde-1/nach6/`.

### Q1-12 Timing-Lob bei fast keinem Treffer
- **Art, Stufe:** Fehler, mittel. **Wo:** T3.
- **Getan:** Übung mit 5 von 32 Treffern beendet, „Genauer ansehen“.
- **Gesehen:** „im Timing · Streuung ±0 ms · Bünde kommen unter ±25 ms dazu“, Mittel im Diagramm.
- **Erwartet:** Aus fünf Treffern keine Aussage; die Bedingung für die Bünde vollständig.
- **Beleg:** lea-2/030; nach6/022. **Nachgeprüft:** ja.
- **Einordnung:** LH-BEW-09 verlangt 8 Treffer; Tendenz und Streuung kamen ab einem.
- **Status:** behoben (#414).

### Q1-13 Pegel: „gut“ markiert, Balken in „zu leise“
- **Art, Stufe:** unverständlich, niedrig. **Wo:** T1, „Pegel und Stimmen“, Übungsseite.
- **Getan:** Saiten klingen lassen.
- **Gesehen:** „gut“ ist unterstrichen, der Balken steht im Bereich „zu leise“; nichts sagt, dass die Spitze zählt.
- **Erwartet:** Balken und Urteil zeigen dasselbe, oder die Seite erklärt den Unterschied.
- **Beleg:** lea-2/005 bis 008, 027, 028. **Nachgeprüft:** ja.
- **Status:** behoben (#412).

### Q1-14 Lektion zeigt nach „leere G-Saite“ drei Stellen
- **Art, Stufe:** unverständlich, niedrig. **Wo:** T2, „Ausprobieren“.
- **Getan:** Die G-Saite gezupft, „Geschafft“.
- **Gesehen:** Das Griffbrett zeigt neben der leeren G-Saite auch D-Saite Bund 5 und A-Saite Bund 10.
- **Erwartet:** Nur die verlangte Stelle.
- **Beleg:** lea-2/017; nach6/016. **Nachgeprüft:** ja.
- **Status:** behoben (#437).

### Q1-15 Unerklärte Begriffe
- **Art, Stufe:** unverständlich, mittel. **Wo:** T1 bis T3.
- **Gesehen:** ohne Erklärung: „Streuung“ (Übungsseite), „ct“, „Klick-Wert“ und „Neigung“, „höher drehen“,
  „E1“/„G2“, die Liedkarte, „Gerüst“, „Tagesübung: Quiz“.
- **Erwartet:** Kein Fachwort ohne Erklärung (J-A1).
- **Beleg:** lea-2/005, 009, 014, 021, 024, 030, 034, 036. **Nachgeprüft:** ja.
- **Status:** behoben (#437).

### Q1-16 Details klappen nach „?“ zu
- **Art, Stufe:** Fehler, mittel. **Wo:** T3, Auswertung.
- **Getan:** „Genauer ansehen“, „?“ bei der Streuung, „Zurück“.
- **Gesehen:** Die Details sind wieder zu.
- **Erwartet:** Zurück an dieselbe Stelle (LH-LRN-09).
- **Beleg:** lea-2/030 bis 033; nach6/027 bis 029. **Nachgeprüft:** ja.
- **Status:** behoben (#414).

### Q1-17 „Weniger Noten“ erst nach „Schließen“
- **Art, Stufe:** Reibung, mittel. **Wo:** T3, Auswertung.
- **Getan:** Rat gelesen.
- **Gesehen:** „… das bietet Kontra an, wenn du hier schließt.“; der hervorgehobene Knopf „Nochmal“ führt daran vorbei.
- **Erwartet:** Den Rat dort annehmen, wo er steht.
- **Beleg:** lea-2/029, 033, 034; nach6/021, 030. **Nachgeprüft:** ja.
- **Status:** behoben (#414).

## Nachspiel nach den Behebungen, 23.12.2026

Neue Testperson, Stand 26f86b19 (#437). T1, T2 und T3: alle **erreicht**, ohne Umweg. Jeder Fund
unten trat beim Wiederholen derselben Schritte in frischer Sitzung genauso auf. Bilder: `lea-3/`,
Nachprüfung `nach7/`.

### Q1-18 „Mit weniger Noten“ zeigt nicht, dass es leichter ist
- **Art, Stufe:** unverständlich, mittel. **Wo:** T3, nach dem ersten Durchlauf.
- **Getan:** „Mit weniger Noten“ gewählt und durchgespielt.
- **Gesehen:** Nichts sagt, dass jetzt 24 statt 32 Noten kommen. Danach 13 % statt 16 %.
- **Erwartet:** Sehen, dass eine leichtere Fassung läuft, und wieder zu allen Noten kommen.
- **Beleg:** lea-3/028 bis 031; nach7/028 bis 031. **Nachgeprüft:** ja.
- **Einordnung:** Die Wahl „Notendichte“ gibt es, in der einfachen Ansicht ist sie ausgeblendet.
- **Status:** behoben (#446).

### Q1-19 Nach „Schließen“ dieselbe Frage und eine leere Spur
- **Art, Stufe:** Reibung, mittel. **Wo:** T3, Auswertung geschlossen.
- **Gesehen:** „Nächster Durchlauf mit weniger Noten?“ steht noch einmal auf der Übungsseite; die
  Spur steht am Ende (0:36 von 0:36) und ist leer.
- **Erwartet:** Das Stück von vorn, ohne die eben übergangene Frage.
- **Beleg:** lea-3/032; nach7/032. **Nachgeprüft:** ja.
- **Status:** behoben (#446).

### Q1-20 Haken der E-Saite verschwindet
- **Art, Stufe:** unverständlich, niedrig. **Wo:** T2, „Ausprobieren“.
- **Getan:** E-Saite geschafft, dann die G-Saite ausprobiert.
- **Gesehen:** „Geschafft“ und „✓ E1“ sind weg.
- **Erwartet:** Geschafftes bleibt stehen.
- **Beleg:** lea-3/014, 015; nach7/014, 015. **Nachgeprüft:** ja.
- **Status:** behoben (#448).

### Q1-21 Weitere Wörter ohne Erklärung
- **Art, Stufe:** unverständlich, mittel. **Wo:** T3, T1.
- **Gesehen:** „Werkstatt“, „Tab-Lane“, „Takt“, „Schleife“, „Mixer“, „Viertel“, „I-IV-V“; beim Schalter
  „Bass hören“ „Begrenzer“ und „Direktmonitor am Interface“, obwohl der Bass in der Laptop-Buchse
  steckt; „dB“ und „Vorzähler“ in der Einrichtung.
- **Erwartet:** Kein Fachwort ohne Erklärung (J-A1).
- **Beleg:** lea-3/005, 008, 022, 023, 028, 035, 039; nach7 ebenso. **Nachgeprüft:** ja.
- **Status:** behoben (#448).

### Q1-22 Bibliothek sagt nicht, was leicht ist
- **Art, Stufe:** Reibung, niedrig. **Wo:** T3, Suche nach einem leichten Stück.
- **Gesehen:** 152 Stücke ohne Stufe; die Reihe beginnt mit Arpeggios.
- **Erwartet:** Ein Hinweis, was für Anfänger ist.
- **Beleg:** lea-3/021; nach7/021. **Nachgeprüft:** ja.
- **Einordnung:** Die Stufen stehen nur unter „Übungen“; dort fand Lea das Stück.
- **Status:** behoben (#448).

## Nicht bestätigt

- **Q1-02 Einrichtung hängt nach „Klinke direkt in den Laptop“** (lea/003 bis 005): Der zweite Klick
  auf „Weiter“ übersprang „Pegel und Stimmen“. Ursache war der Testaufbau: Beim Öffnen des Eingangs
  liest Kontra die Testaufnahme ein, und die war zehn Minuten lang (1,7 und 1,9 s, nach3/008 bis
  017). Mit einer Minute wechselt der Schritt sofort (nach5/001, 0,2 s nach dem Klick). Ob ein echtes
  Gerät beim Öffnen bremst, ist offen.
- **Kein sichtbarer Einzähler** (lea/026): In frischer Sitzung steht 1-2-3-4 groß im Bild
  (nach/005 bis 009). Leas erstes Bild entstand 8 s nach dem Klick, als das Zählen vorbei war.
  Dass der Start bei ihr länger wirkte, kann an derselben langen Aufnahme liegen.
- **Hinweis zur Laptop-Buchse bei gewähltem Interface** (Nachspiel): kam vom Schalter
  `--input-profile laptop-jack` des Testaufbaus.
- **„Zu leise“ in der Pause zwischen zwei Tönen** (lea/005): nicht nachgestellt.

## Nicht getestet

- Eigene Datei importieren, „Warten“, „Werkstatt“, „Frei spielen“, Griffbrett, Gehör, die übrigen
  Lektionen, Latenzmessung.
- Alles Hörbare: Klick, Begleitung, „Anhören“.
- Echter Bass, echtes Interface, andere Personas.

## Vorfälle (Testumgebung)

Keine.
