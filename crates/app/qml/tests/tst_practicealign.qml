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
        function t(key) { return key }
    }
    readonly property QtObject ctl: QtObject {
        property string mode: "song"
        property string view: "combined"
        property bool playing: false
        property bool call: false
        property real position: 0
        property real duration: 8
        property string barsJson: JSON.stringify(root.barsShown)
        property string notesJson: JSON.stringify(root.notesShown)
        property string staffJson: JSON.stringify({ notes: root.notesShown, rests: [], keyFifths: 3, chords: [] })
        property string stringNamesJson: JSON.stringify(["E", "A", "D", "G"])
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
    }
}
