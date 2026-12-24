import QtQuick
import QtTest
import Kante
import ".."

// The path from the core to the views (QA Q2-02, Q2-03): data/written.json is what the core
// gives for a file (appcore test `the_views_get_what_the_file_writes`). Run by
// scripts/check-video.sh.
Item {
    id: root
    width: 1200
    height: 600

    readonly property int staffSettleMs: 0
    function applicationWindow() { return root }

    property var written: ({ notes: [], staff: { notes: [], rests: [] } })
    readonly property var bars: [{ time: 0, number: 1, numerator: 4, denominator: 4,
                                    keyFifths: -1 }]

    Component.onCompleted: {
        var request = new XMLHttpRequest()
        request.open("GET", Qt.resolvedUrl("data/written.json"), false)
        request.send()
        written = JSON.parse(request.responseText)
    }

    NotationStaff {
        id: staff
        width: root.width
        height: 300
        bars: root.bars
        keyFifths: -1
        notes: root.written.staff.notes
        rests: root.written.staff.rests
    }

    TabStaff {
        id: tab
        y: 300
        width: root.width
        height: 300
        bars: root.bars
        strings: 4
        stringNames: ["E", "A", "D", "G"]
        notes: root.written.notes
    }

    TestCase {
        name: "WrittenNotes"
        when: windowShown

        // Whether some text under `item` is `glyph`.
        function shows(item, glyph) {
            if (item.text === glyph && item.visible) {
                return true
            }
            for (var i = 0; i < item.children.length; i++) {
                if (shows(item.children[i], glyph)) {
                    return true
                }
            }
            return false
        }

        function test_writtenSharpIsDrawn() {
            staff.position = 0
            tryVerify(function() { return staff.Accessible.description.indexOf("F♯") >= 0 },
                      1000, staff.Accessible.description)
        }

        function test_tripletShowsItsThree() {
            tryVerify(function() { return shows(tab, "\uE883") }, 1000, "no triplet 3 in the tab")
        }
    }
}
