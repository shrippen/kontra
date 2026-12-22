import QtQuick
import QtTest
import Kante

// Ear training on a small window (LH-LRN-03, J-C4). Run by scripts/check-video.sh.
Item {
    id: root
    width: 853
    height: 480

    readonly property QtObject texts: QtObject {
        function t(key) { return key }
    }
    readonly property QtObject ctl: QtObject {
        property string tuningJson: '[{"name":"E"},{"name":"A"},{"name":"D"},{"name":"G"}]'
        property bool lowStringOnTop: false
        property real promptVolume: 0.8
        property string earState: JSON.stringify({ prompt: "chord", solved: false, prompting: false, total: 1,
            progress: 0, silent: true, played: [], positions: [], reveal: "", score: "0" })
        function earStart(kind) {}
        function earStop() {}
        function earPlay() {}
        function earNext() {}
        function changeVolume(name, value) {}
    }
    function applicationWindow() { return root }
    function readingPad(pageWidth) { return 16 }

    Loader {
        id: loader
        anchors.fill: parent
        source: Qt.resolvedUrl("../EarPage.qml")
    }

    TestCase {
        name: "EarPage"
        when: windowShown

        function slider(item) {
            if (item.Accessible.name === "mixer.prompt" && item.moved !== undefined) {
                return item
            }
            for (const child of item.children) {
                const found = slider(child)
                if (found) {
                    return found
                }
            }
            return null
        }

        // Review #400: moved to the end of the page, the prompt volume lay below a small window,
        // and the page did not scroll.
        function test_thePromptVolumeIsReachable() {
            tryVerify(function() { return loader.status === Loader.Ready })
            const volume = slider(loader.item)
            verify(volume !== null)
            volume.forceActiveFocus(Qt.TabFocusReason)
            tryVerify(function() { return volume.mapToItem(root, 0, volume.height).y <= root.height }, 1000, "inside the window")
        }
    }
}
