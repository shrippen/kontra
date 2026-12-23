import QtQuick
import QtTest
import Kante
import ".."

// Fretboard and position hint with one of two calls hidden (review #383): the held note counts
// among all notes, the views hold only the shown ones. Run by scripts/check-video.sh.
//
//   note      0 1 | 2 3        call 1 (0 1) hidden, call 2 (2 3) shown
//   time      0 1 | 2 3 s
Item {
    id: root
    width: 1296
    height: 792

    readonly property QtObject texts: QtObject {
        function t(key) { return key }
    }
    property QtObject ctl: QtObject {
        property string mode: "wait"
        property string view: "combined"
        property bool call: true
        property bool probing: false
        property string callHidden: "[[0, 2]]"
        property int holdingIndex: -1
        property real position: 0
        property string notesJson: JSON.stringify([0, 1, 2, 3].map(function(i) {
            return { time: i, duration: 1, string: 1, fret: i, position: i + 1, midi: 33 + i, finger: 0 }
        }))
        property string barsJson: JSON.stringify([{ time: 0, number: 1 }, { time: 2, number: 2 }])
    }
    function applicationWindow() { return root }

    Component {
        id: pageComponent
        PracticePage {
            width: 1296
            height: 792
        }
    }

    TestCase {
        name: "PracticeCalls"
        when: windowShown

        function test_heldNoteOfAShownCall() {
            root.ctl.holdingIndex = 2
            var page = createTemporaryObject(pageComponent, root)
            compare(page.shown.length, 2)
            verify(page.nextNote, "marker")
            compare(page.nextNote.midi, 35)
        }

        function test_heldNoteOfAHiddenCall() {
            root.ctl.holdingIndex = 0
            var page = createTemporaryObject(pageComponent, root)
            compare(page.nextNote, null)
            compare(page.shift, null)
        }

        function test_shiftCountsFromTheShownNote() {
            root.ctl.holdingIndex = -1
            root.ctl.position = 2
            var page = createTemporaryObject(pageComponent, root)
            compare(page.nextNote.midi, 35)
            compare(page.shift.position, 4)
            compare(page.shift.bar, 2)
        }

        function test_noNextNoteAfterTheLast() {
            root.ctl.holdingIndex = -1
            root.ctl.position = 10
            var page = createTemporaryObject(pageComponent, root)
            compare(page.nextNote, null)
        }
    }
}
