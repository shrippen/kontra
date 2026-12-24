import QtQuick
import QtCore
import QtTest
import Kante
import ".."

// The workshop keeps the notes readable before playing (B6, P4 at 1280×720, 150 %: they had
// about 50 px). P7 (1920×1080, 200 %) has more room. Readable is one tablature system with its
// rhythm, about 8.6 line spacings of unit(14) = unit(120); B1 measured 100 px cutting the low
// string. The settings behind "Mehr Einstellungen" fold and unfold by keyboard.
// German texts, the longest. Run by scripts/check-video.sh.
Item {
    id: root
    width: 812
    height: 540

    readonly property QtObject texts: Texts {
        source: {
            const request = new XMLHttpRequest()
            request.open("GET", Qt.resolvedUrl("../../../appcore/i18n/de.json"), false)
            request.send()
            return request.responseText
        }
    }
    property bool presenting: false
    property bool resizing: false
    property int staffSettleMs: 0
    property QtObject ctl: QtObject {
        property string mode: "workshop"
        property string view: "tab"
        property string title: "Etude 1"
        property string artist: ""
        property string nextTitle: ""
        property string backingName: ""
        property string pocket: "free"
        property string stemsJson: ""
        property string chainJson: "null"
        property string savedLoopsJson: "[]"
        property string tracksJson: JSON.stringify({ names: ["Bass"], current: 0 })
        property string stringNamesJson: JSON.stringify(["G", "D", "A", "E"])
        property string keyRangeJson: JSON.stringify({ low: 28, high: 60, names: [] })
        property string recentJson: "[]"
        function folderUrl(path) { return /\/(exercises|packages)\/|^\/data\/pieces\//.test(path) ? "" : "file://" + path.substring(0, path.lastIndexOf("/")) }
        property string notesJson: JSON.stringify([
            { time: 0, duration: 0.5, string: 3, fret: 0, midi: 28, position: 1, finger: 0 },
            { time: 1, duration: 0.5, string: 3, fret: 3, midi: 31, position: 1, finger: 3 }])
        property string barsJson: JSON.stringify([
            { time: 0, number: 1 }, { time: 2, number: 2 }, { time: 4, number: 3 }, { time: 6, number: 4 }])
        property string staffJson: JSON.stringify({ notes: [], rests: [], keyFifths: 0, chords: [] })
        property bool loaded: true
        property bool playing: false
        property int countInBeat: 0
        property bool call: false
        property string callHidden: "[]"
        property bool probing: false
        property bool simpleView: false
        property bool showMixer: false
        property bool startPresenting: false
        property bool showAlign: false
        property bool fretboardShown: true
        property bool backingLoading: false
        property bool runKept: false
        property bool metronome: true
        property bool countIn: true
        property bool lowStringOnTop: false
        property bool leftHanded: false
        property bool densityFixed: false
        property bool clipped: false
        property bool suggestLaptop: false
        property bool qaRun: true
        property string connection: "jack"
        property string midiPortName: ""
        property string levelState: ""
        property string inputState: "idle"
        property string inputDetail: ""
        property string playMarks: "full"
        property string holdingText: ""
        property string densityText: ""
        property int holdingIndex: -1
        property int transpose: 0
        property int transposeMax: 12
        property int density: 100
        property int densitySuggestion: 0
        property int passes: 0
        property real loopStart: 0
        property real loopEnd: 4
        property real position: 0
        property real duration: 8
        property real speed: 1
        property real targetSpeed: 1
        property real passRate: -1
        property real bandLow: 0.8
        property real bandHigh: 0.9
        property real peakDb: -60
        property real rmsDb: -60
        function choicesJson() {
            return JSON.stringify({
                mode: ["play", "song", "wait", "workshop"],
                view: ["lane", "tab", "notation", "combined", "keys"],
                pocket: ["free", "onbeat", "laidback", "pushed"]
            })
        }
        property bool played: false
        function songMap() {
            return JSON.stringify({ values: played ? [1, 0.5, 0.2, 0.9] : [], labels: ["1", "2", "3", "4"], tips: [],
                                    loop: null, played: played })
        }
        function loadedGoal() { return "" }
        function loopBars(from, to) {}
        function changeMode(m) { mode = m }
        function changeView(v) { view = v }
        property var asked: []
        function changeDensity(percent, lock) { asked = asked.concat([percent + " " + lock]); density = percent }
    }
    function applicationWindow() { return root }

    Component {
        id: pageComponent
        PracticePage {}
    }

    TestCase {
        name: "WorkshopRoom"
        when: windowShown

        property int kindBefore
        function initTestCase() {
            kindBefore = KanteStyle.kind
            KanteStyle.kind = KanteStyle.Kind.Kante
        }
        function cleanupTestCase() { KanteStyle.kind = kindBefore }
        function init() {
            root.ctl.playing = false
            root.ctl.levelState = ""
            root.ctl.suggestLaptop = false
            root.ctl.inputState = "idle"
        }

        // The page beside the sidebar: the window minus about 150 px.
        function pageAt(width, height, view) {
            root.ctl.view = view
            var page = createTemporaryObject(pageComponent, root, { width: width, height: height })
            verify(page, "page created")
            waitForRendering(page)
            return page
        }

        function test_notesReadable_data() {
            var rows = []
            var screens = [{ name: "p4", w: 680, h: 480 }, { name: "p4 wide", w: 705, h: 480 }, { name: "p7", w: 812, h: 540 }]
            var views = ["lane", "tab", "combined"]
            screens.forEach(function(s) {
                views.forEach(function(v) { rows.push({ tag: s.name + " " + v, w: s.w, h: s.h, view: v }) })
            })
            return rows
        }

        function test_notesReadable(data) {
            var page = pageAt(data.w, data.h, data.view)
            var notes = findChild(page, "notes")
            verify(notes, "notes")
            tryVerify(function() { return notes.height >= KanteStyle.unit(120) }, 1000,
                      "notes " + notes.height + " of " + page.height)
        }

        // No room for a staff over a tablature: the tablature alone, readable (owner 22.12.).
        function test_combinedShowsTheTabInALowWindow() {
            var low = pageAt(680, 480, "combined")
            tryCompare(low, "staffLeftOut", true)
            var high = pageAt(1000, 1000, "combined")
            tryCompare(high, "staffLeftOut", false)
        }

        // Review #398: the line that explains chord symbols came and went with the staff, which
        // changed the room that decides about the staff: the window froze at some heights.
        function test_combinedSettlesAtEveryHeight_data() {
            return [{ tag: "play, wide", mode: "play", width: 1100 },
                    { tag: "workshop, wide", mode: "workshop", width: 1100 },
                    { tag: "play, narrow", mode: "play", width: 720 }]
        }
        function test_combinedSettlesAtEveryHeight(data) {
            var bars = root.ctl.barsJson
            root.ctl.barsJson = JSON.stringify([
                { time: 0, number: 1, chord: "Am" }, { time: 2, number: 2 },
                { time: 4, number: 3 }, { time: 6, number: 4 }])
            root.ctl.mode = data.mode
            for (var height = 600; height <= 900; height += 10) {
                var page = pageAt(data.width, height, "combined")
                verify(page.staffLeftOut === true || page.staffLeftOut === false)
            }
            root.ctl.mode = "workshop"
            root.ctl.barsJson = bars
        }

        // Side by side the meter keeps its width whatever the advice says, and no advice is cut
        // (review #398: 207 to 442 px, the laptop's advice without its end).
        function test_adviceFitsBesideTheMeter_data() {
            return [{ tag: "p4", w: 680, h: 480 }, { tag: "p7", w: 812, h: 540 }]
        }

        function test_adviceFitsBesideTheMeter(data) {
            var page = pageAt(data.w, data.h, "tab")
            var meter = findChild(page, "levelMeter")
            var advice = findChild(page, "levelAdvice")
            verify(meter && advice, "level row")
            root.ctl.playing = true
            root.ctl.inputState = "connected"
            waitForRendering(page)
            var width = meter.width
            var states = ["silent", "quiet", "loud", "clip", "good"]
            for (var i = 0; i < states.length * 2; i++) {
                root.ctl.levelState = states[i % states.length]
                root.ctl.suggestLaptop = i >= states.length
                waitForRendering(page)
                compare(meter.width, width, states[i % states.length])
                compare(cut(advice), "", "cut")
            }
        }

        // The first shown text that is cut, "" if none.
        function cut(item) {
            if (!item.visible) {
                return ""
            }
            if (item.truncated === true) {
                return item.text
            }
            for (var i = 0; i < item.children.length; i++) {
                var found = cut(item.children[i])
                if (found !== "") {
                    return found
                }
            }
            return ""
        }

        // Play, level and advice do not move the notes (owner 12.11.), side by side too.
        function test_notesSteadyWhilePlaying() {
            var page = pageAt(705, 480, "tab")
            var notes = findChild(page, "notes")
            var before = notes.height
            root.ctl.playing = true
            root.ctl.countInBeat = 1
            waitForRendering(page)
            compare(notes.height, before, "count-in")
            root.ctl.countInBeat = 0
            root.ctl.levelState = "quiet"
            waitForRendering(page)
            compare(notes.height, before)
            root.ctl.playing = false
            root.ctl.levelState = ""
        }

        // QA Q2-01: a section in the workshop with its loop, all settings open and the note bar
        // under the page. The windows of the finding, less sidebar and note bar.
        function test_sectionKeepsTheNotes_data() {
            var rows = []
            var screens = [{ name: "1600x900", w: 1440, h: 842 }, { name: "1366x800", w: 1206, h: 742 },
                           { name: "1280x720", w: 1120, h: 662 }]
            var views = ["lane", "tab", "notation", "combined"]
            screens.forEach(function(s) {
                views.forEach(function(v) { rows.push({ tag: s.name + " " + v, w: s.w, h: s.h, view: v }) })
            })
            return rows
        }

        function test_sectionKeepsTheNotes(data) {
            var bars = root.ctl.barsJson
            root.ctl.barsJson = JSON.stringify([
                { time: 0, number: 1, chord: "Am", section: "Strophe" }, { time: 2, number: 2 },
                { time: 4, number: 3 }, { time: 6, number: 4 }])
            root.ctl.backingName = "Song.mp3"
            root.ctl.stemsJson = JSON.stringify({ state: "off", available: false, text: "Demucs" })
            root.ctl.savedLoopsJson = JSON.stringify([{ from: 0, to: 1 }])
            root.ctl.played = true
            var page = pageAt(data.w, data.h, data.view)
            page.unfolded = true
            waitForRendering(page)
            var notes = findChild(page, "notes")
            var least = KanteStyle.unit(data.view === "combined" ? 220 : 160)
            tryVerify(function() { return notes.height >= least }, 1000, "notes " + notes.height)
            var transport = findChild(page, "transport")
            var bottom = transport.mapToItem(page, 0, transport.height).y
            verify(bottom <= page.height, "transport ends at " + bottom + " of " + page.height)
            var footer = findChild(page, "footer")
            verify(notes.mapToItem(page, 0, notes.height).y <= footer.mapToItem(page, 0, 0).y, "notes under footer")
            var rows = findChild(page, "controlRows")
            verify(rows.height >= KanteStyle.heightMedium, "settings " + rows.height)
            if (data.view === "notation") {
                var staff = findChild(page, "bassStaff")
                tryVerify(function() { return staff.systemHeight <= staff.height + 1 }, 1000,
                          "line " + staff.systemHeight + " in " + staff.height)
            }
            root.ctl.barsJson = bars
            root.ctl.backingName = ""
            root.ctl.stemsJson = ""
            root.ctl.savedLoopsJson = "[]"
            root.ctl.played = false
        }

        // The staff's line fits its room with rehearsal marks and chords, too: the low B under
        // the staff was cut (QA Q2-01).
        function test_staffLineFitsWithSections() {
            var bars = root.ctl.barsJson
            root.ctl.barsJson = JSON.stringify([
                { time: 0, number: 1, chord: "Am", section: "Strophe" }, { time: 2, number: 2 },
                { time: 4, number: 3 }, { time: 6, number: 4 }])
            root.ctl.mode = "song"
            var page = pageAt(705, 480, "notation")
            var staff = findChild(page, "bassStaff")
            tryVerify(function() { return staff !== null && staff.systemHeight <= staff.height + 1 }, 1000,
                      "line " + staff.systemHeight + " in " + staff.height)
            root.ctl.mode = "workshop"
            root.ctl.barsJson = bars
        }

        function named(item, name) {
            if (item.Accessible.name === name && item.visible) {
                return item
            }
            for (var i = 0; i < item.children.length; i++) {
                var found = named(item.children[i], name)
                if (found) {
                    return found
                }
            }
            return null
        }

        // QA Q2-05: a click broke the binding, the mark stayed on "run" while the workshop ran.
        function test_modeMarkFollowsAfterAClick() {
            var page = pageAt(1440, 842, "tab")
            var modes = named(page, root.texts.t("mode.title"))
            verify(modes, "modes")
            var views = named(page, root.texts.t("view.title"))
            verify(views, "views")
            // As a click does it (KanteSegmented).
            modes.currentIndex = 1
            modes.activated(1)
            root.ctl.mode = "workshop"
            compare(modes.currentIndex, 3)
            views.currentIndex = 0
            views.activated(0)
            root.ctl.view = "tab"
            compare(views.currentIndex, 1)
        }

        // QA Q1-18: a thinned copy says so in the simple view, too, with the way back.
        function test_thinnedPieceSaysSo() {
            root.ctl.mode = "song"
            root.ctl.simpleView = true
            var page = pageAt(812, 540, "tab")
            var note = findChild(page, "thinned")
            verify(note !== null && !note.visible, "all notes: no line")
            root.ctl.density = 75
            tryCompare(note, "visible", true)
            var back = findChild(page, "allNotes")
            compare(note.children[0].text, root.texts.t("density.thinned", { percent: 75 }))
            waitForRendering(page)
            mouseClick(back)
            compare(root.ctl.asked, ["100 free"])
            compare(note.visible, false)
            root.ctl.simpleView = false
            root.ctl.mode = "workshop"
        }

        // QA Q2-20: presenting, staff and tablature grow into the room between them.
        function test_presentationUsesTheRoom() {
            root.presenting = true
            var page = pageAt(1280, 720, "combined")
            var staff = findChild(page, "combinedBass")
            var tab = findChild(page, "combinedTab")
            tryVerify(function() { return staff.staffSpace >= KanteStyle.unit(18) }, 1000, "staff " + staff.staffSpace)
            verify(tab.lineSpacing >= KanteStyle.unit(25), "tab " + tab.lineSpacing)
            var needed = staff.systemHeight + tab.implicitHeight
            var notes = findChild(page, "notes")
            verify(needed <= notes.height + 1, "needs " + needed + " of " + notes.height)
            root.presenting = false
        }

        // Review #446: in a run-through with the song map, "notes + tab" needs the fretboard's room.
        function test_fretboardGivesWayToStaffAndTab() {
            root.ctl.mode = "song"
            root.ctl.played = true
            var page = pageAt(1440, 842, "combined")
            var rows = findChild(page, "controlRows")
            var notes = findChild(page, "notes")
            var footer = findChild(page, "footer")
            wait(300)
            verify(!page.fretboardRoom, "fretboard stays, settings " + rows.height + " of " + rows.contentHeight)
            tryVerify(function() { return notes.height >= KanteStyle.unit(290) }, 1000, "notes " + notes.height)
            root.ctl.played = false
            root.ctl.mode = "workshop"
        }

        // Review #446: presenting, the tablature grows, and with it the room each note needs.
        // Sixteenths at frets 10 to 14, every fourth a ghost note, at the beamer.
        function test_presentationKeepsDenseBarsApart() {
            var before = root.ctl.notesJson
            var notes = []
            for (var i = 0; i < 64; i++) {
                notes.push({ time: i / 8, duration: 0.125, beats: 0.25, string: i % 4, fret: 10 + i % 5,
                             midi: 40, technique: i % 4 === 3 ? "ghost" : "" })
            }
            root.ctl.notesJson = JSON.stringify(notes)
            root.presenting = true
            var page = pageAt(1920, 1080, "combined")
            var tab = findChild(page, "combinedTab")
            tryVerify(function() { return tab.lineSpacing > KanteStyle.unit(25) }, 1000, "tab " + tab.lineSpacing)
            var needed = 16 * KanteStyle.unit(26) * tab.lineSpacing / KanteStyle.unit(14)
            tryVerify(function() { return tab.barWidth >= needed - 1 }, 1000,
                      "bar " + tab.barWidth + " of " + needed)
            root.presenting = false
            root.ctl.notesJson = before
        }

        // QA Q2-19: the backing track's dialog starts where the loaded piece lies; a bundled
        // exercise lies out of the way, so there it starts in Music as before.
        function test_backingStartsBesideThePiece() {
            var page = pageAt(812, 540, "tab")
            page.openBacking()
            var dialog = findChild(page, "backingLoader").item
            var music = StandardPaths.writableLocation(StandardPaths.MusicLocation).toString()
            dialog.close()

            root.ctl.recentJson = JSON.stringify([{ path: "/home/p/alt/a.gp", lastUnix: 10 },
                                                  { path: "/home/p/band/b.gp", lastUnix: 20 }])
            page.openBacking()
            compare(dialog.currentFolder.toString(), "file:///home/p/band")
            dialog.close()

            root.ctl.recentJson = JSON.stringify([{ path: "/usr/share/kontra/exercises/e.musicxml", lastUnix: 30 }])
            page.openBacking()
            compare(dialog.currentFolder.toString(), music)
            dialog.close()

            // Review #447: an opened package lies in Kontra's data, an own folder may be named
            // "pieces".
            root.ctl.recentJson = JSON.stringify([{ path: "/data/packages/Pop/pop.mid", lastUnix: 40 }])
            page.openBacking()
            compare(dialog.currentFolder.toString(), music)
            dialog.close()

            root.ctl.recentJson = JSON.stringify([{ path: "/home/p/Musik/pieces/c.gp", lastUnix: 50 }])
            page.openBacking()
            compare(dialog.currentFolder.toString(), "file:///home/p/Musik/pieces")
            dialog.close()
            root.ctl.recentJson = "[]"
            // The dialog was a window of its own: the keys go to the tests' window again.
            root.Window.window.requestActivate()
            tryVerify(function() { return root.Window.window.active })
        }

        function button(item, text) {
            if (item.text === text && item.checkable === true && item.visible) {
                return item
            }
            for (var i = 0; i < item.children.length; i++) {
                var found = button(item.children[i], text)
                if (found) {
                    return found
                }
            }
            return null
        }

        function test_settingsFoldByKeyboard() {
            var page = pageAt(705, 480, "tab")
            var fold = button(page, root.texts.t("practice.unfold"))
            verify(fold, "button")
            verify(page.lean, "folded at first")
            fold.forceActiveFocus(Qt.TabFocusReason)
            keyClick(Qt.Key_Space)
            verify(!page.lean, "unfolded")
            compare(fold.text, root.texts.t("practice.fold"))
            keyClick(Qt.Key_Space)
            verify(page.lean, "folded again")
        }
    }
}
