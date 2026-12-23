import QtQuick
import QtQuick.Layouts
import QtTest
import Kante
import ".."

// The notes take the room the practice page's column leaves (owner 12.11.: one tab line in
// the middle of an empty page). Call and response is a layout itself; a nested layout with
// no child shown fills by default and took half the room. The song map stands beside it.
// Run by scripts/check-video.sh.
Item {
    id: root
    width: 1200
    height: 900

    // The components read ctl and texts from the application window.
    readonly property QtObject texts: QtObject {
        function t(key) { return key }
    }
    readonly property QtObject ctl: QtObject {
        property bool playing: false
        property bool call: false
        property string callHidden: "[]"
        function changeCall(on) {}
        function songMap() {
            return JSON.stringify({ values: [1, 0.5], labels: ["1", "2"], tips: [], loop: null, played: true })
        }
    }
    function applicationWindow() { return root }

    ColumnLayout {
        id: column
        anchors.fill: parent
        spacing: 0
        SongMap {
            id: map
            Layout.fillWidth: true
        }
        CallResponse {
            id: call
            Layout.fillWidth: true
        }
        Item {
            id: notes
            Layout.fillWidth: true
            Layout.fillHeight: true
        }
    }

    TestCase {
        name: "PracticeColumn"
        when: windowShown

        function cleanup() { root.ctl.playing = false }

        // At "Play" the song map went and the notes jumped up by its height.
        function test_notesStayAtPlay() {
            waitForRendering(column)
            const y = notes.y
            root.ctl.playing = true
            waitForRendering(column)
            compare(notes.y, y)
            compare(map.opacity, 0)
            verify(!map.enabled)
        }

        // Controls for between runs fade at "Play"; their place stays (owner 22.12.).
        function test_controlsRestAtPlay() {
            call.possible = true
            waitForRendering(column)
            const y = notes.y
            const row = call.children[0]
            compare(row.opacity, 1)
            root.ctl.playing = true
            tryCompare(row, "opacity", 0)
            verify(!row.enabled)
            compare(notes.y, y)
            root.ctl.playing = false
            tryCompare(row, "opacity", 1)
            call.possible = false
        }

        function test_notesTakeTheRoom() {
            waitForRendering(column)
            verify(map.visible)
            compare(call.height, 0)
            compare(notes.height, column.height - map.implicitHeight)
        }
    }
}
