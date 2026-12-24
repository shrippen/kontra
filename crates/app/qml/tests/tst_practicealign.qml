import QtQuick
import QtTest
import Kante
import ".."

// Notation over tablature: each note stands over its fret number (LH-ANZ-04, review #400).
// Run by scripts/check-video.sh.
Item {
    id: root
    width: 1296
    height: 792

    // The key and the wider clef make the notation's bars start later than the tablature's.
    readonly property var barsShown: [{ time: 0, keyFifths: 3 }, { time: 2 }, { time: 4 }, { time: 6 }]
    readonly property var notesShown: [0, 0.5, 1, 2, 3, 4, 5, 6, 7.5].map(function(t) {
        return { time: t, duration: 0.5, beats: 1, midi: 40, string: 1, fret: 2 }
    })

    readonly property QtObject texts: QtObject {
        function t(key) { return key === "app.locale" ? "de" : key }
    }
    readonly property var fourStrings: ["E", "A", "D", "G"]
    readonly property QtObject ctl: QtObject {
        property string mode: "song"
        property string language: ""
        property string view: "combined"
        property bool playing: false
        property bool call: false
        property real position: 0
        property real duration: 8
        property real speed: 1
        property string barsJson: JSON.stringify(root.barsShown)
        property string notesJson: JSON.stringify(root.notesShown)
        property string staffJson: JSON.stringify({ notes: root.notesShown, rests: [], keyFifths: 3, chords: [] })
        property string stringNamesJson: JSON.stringify(root.fourStrings)
        function choicesJson() {
            return JSON.stringify({ mode: ["song"], view: ["combined"], pocket: ["free"] })
        }
    }
    function applicationWindow() { return root }

    Component {
        id: pageComponent
        PracticePage {
            width: root.width
            height: root.height
        }
    }

    TestCase {
        name: "PracticeAlign"
        when: windowShown

        function transportOf(item) {
            if (item.positionText !== undefined) {
                return item
            }
            return Array.from(item.children).reduce(function(found, child) { return found || transportOf(child) }, null)
        }

        // QA Q1-10: at 70 % the clock moved 7 s in 10 s.
        function test_transportCountsRealSeconds() {
            const page = createTemporaryObject(pageComponent, root)
            root.ctl.position = 4
            compare(transportOf(page).positionText, "0:04 / 0:08")
            root.ctl.speed = 0.5
            compare(transportOf(page).positionText, "0:08 / 0:16")
            root.ctl.speed = 1
            root.ctl.position = 0
        }

        // Review #453: the decimal sign follows Kontra's language, not the system's.
        function test_transportWritesKontrasDecimals() {
            const page = createTemporaryObject(pageComponent, root)
            compare(transportOf(page).locale.decimalPoint, ",")
        }

        function test_notesStandOverTheirFrets() {
            const page = createTemporaryObject(pageComponent, root)
            tryVerify(function() { return page.noteViews.length === 4 })
            const bass = page.noteViews[2]
            const tab = page.noteViews[3]
            waitForRendering(page)
            compare(tab.barList.length, root.barsShown.length)

            for (const note of root.notesShown) {
                const bar = Math.floor(note.time / 2)
                compare(tab.xOf(note.time, bar), bass.xOf(note.time, bar), "time " + note.time)
            }
        }

        // A low window (P4: 1280x720 at 150 %, review #401): the staff stopped shrinking and lay on
        // the tablature. Where both do not fit, the tablature stays and a line says why.
        function test_staffNeverLiesOnTheTab_data() {
            return [{ tag: "P4", mode: "song", width: 853, height: 480, staff: false, cramped: true },
                    { tag: "P4 workshop", mode: "workshop", width: 853, height: 600, staff: false },
                    { tag: "folded", mode: "song", width: 853, height: 760, staff: true },
                    { tag: "narrow, unfolded", mode: "song", width: 853, height: 880, staff: true },
                    { tag: "wide, unfolded", mode: "song", width: 1150, height: 790, staff: true },
                    { tag: "workshop, folded", mode: "workshop", width: 1150, height: 899, staff: true },
                    { tag: "workshop, unfolded", mode: "workshop", width: 1150, height: 900, staff: true },
                    { tag: "narrow workshop", mode: "workshop", width: 853, height: 990, staff: true },
                    { tag: "parts", mode: "song", width: 1150, height: 880, staff: true, section: "Refrain" },
                    { tag: "parts, workshop", mode: "workshop", width: 1150, height: 1000, staff: true, section: "Refrain" },
                    { tag: "parts, five strings", mode: "workshop", width: 853, height: 640, staff: false,
                      section: "Refrain", strings: ["B", "E", "A", "D", "G"] }]
        }
        function test_staffNeverLiesOnTheTab(row) {
            root.ctl.mode = row.mode
            root.ctl.stringNamesJson = JSON.stringify(row.strings || root.fourStrings)
            if (row.section) {
                root.ctl.barsJson = JSON.stringify(root.barsShown.map(b => Object.assign({}, b, { section: row.section })))
            }
            const page = createTemporaryObject(pageComponent, root, { width: row.width, height: row.height })
            tryVerify(function() { return page.noteViews.length === 4 })
            const bass = page.noteViews[2]
            const tab = page.noteViews[3]
            waitForRendering(page)
            compare(bass.visible, row.staff)
            compare(page.staffLeftOut, !row.staff)
            verify(tab.visible)
            // All its strings within the room for the notes. At P4's 480 px the page here, with rows the
            // app hides, leaves next to none: that case tells only that the staff is gone.
            const room = tab.parent.height - tab.y
            verify(row.cramped || tab.systemHeight <= room + 0.5, "the tab needs " + tab.systemHeight + " of " + room)
            if (bass.visible) {
                verify(bass.y + bass.implicitHeight <= tab.y, "staff ends at " + (bass.y + bass.implicitHeight))
            }
        }
        function cleanup() {
            root.ctl.mode = "song"
            root.ctl.stringNamesJson = JSON.stringify(root.fourStrings)
            root.ctl.barsJson = JSON.stringify(root.barsShown)
        }
    }
}
