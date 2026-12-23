import QtQuick
import QtTest
import Kante

// The level meter on the tuner page names bar and tick (QA Q1-13). Run by scripts/check-video.sh.
Item {
    id: root
    width: 1100
    height: 720

    readonly property QtObject texts: QtObject {
        // The German advice: it wraps and takes the height the app gives it.
        property var german: ({})
        function t(key) { return key.startsWith("advice.") ? german[key] || key : key }
    }
    readonly property QtObject ctl: QtObject {
        property string tuningJson: JSON.stringify([{ name: "E", midi: 28 }, { name: "A", midi: 33 },
                                                     { name: "D", midi: 38 }, { name: "G", midi: 43 }])
        property string tunerNote: ""
        property real tunerMidi: 0
        property real tunerCents: 0
        property bool tunerActive: false
        property bool loaded: false
        property real peakDb: -12
        property real rmsDb: -40
        property bool clipped: false
        property string levelState: "good"
        property bool suggestLaptop: false
        property string inputState: "idle"
        property string inputDetail: ""
        property string connection: "interface"
        function startTuner() { tunerActive = true }
        function stopTuner() { tunerActive = false }
        function changeConnection(c) {}
    }
    function applicationWindow() { return root }
    function readingPad(pageWidth) { return 0 }
    function show(name) {}

    Loader {
        id: loader
        anchors.fill: parent
        source: Qt.resolvedUrl("../TunerPage.qml")
    }

    TestCase {
        name: "TunerLevel"
        when: windowShown

        function initTestCase() {
            const request = new XMLHttpRequest()
            request.open("GET", Qt.resolvedUrl("../../../appcore/i18n/de.json"), false)
            request.send()
            root.texts.german = JSON.parse(request.responseText)
        }

        function test_levelMarksAreNamed() {
            verify(loader.item !== null, "TunerPage loads")
            const legend = findChild(loader.item, "levelLegend")
            verify(legend !== null && legend.visible, "no legend under the level meter")
        }

        // With the key the meter is taller: in a window of this height, level and advice in one
        // column ran out of the page.
        function test_levelStaysOnPage() {
            root.width = 640
            root.height = 560
            root.ctl.levelState = "quiet"
            root.ctl.suggestLaptop = true
            const meter = findChild(loader.item, "levelLegend").parent
            waitForRendering(loader.item)
            tryVerify(function() {
                return meter.parent.mapToItem(loader.item, 0, meter.parent.height).y <= loader.item.height
            }, 1000, "level and advice end below the page")
        }
    }
}
