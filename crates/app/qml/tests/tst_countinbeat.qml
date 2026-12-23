import QtQuick
import QtTest
import Kante
import ".."

// The count-in shows its beat over the notes and is gone when the piece runs. Run by
// scripts/check-video.sh.
Item {
    id: root
    width: 600
    height: 300

    readonly property QtObject ctl: QtObject { property int countInBeat: 0 }
    function applicationWindow() { return root }

    CountInBeat { id: beat }

    TestCase {
        name: "CountInBeat"
        when: windowShown

        function test_countsAlong() {
            verify(!beat.visible)
            root.ctl.countInBeat = 3
            verify(beat.visible)
            compare(beat.text, "3")
            verify(beat.height <= root.height, "taller than the notes' room: " + beat.height)
            root.ctl.countInBeat = 0
            verify(!beat.visible)
        }
    }
}
