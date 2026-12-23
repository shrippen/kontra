import QtQuick
import QtTest
import Kante

// The level meter on the tuner page names bar and tick (QA Q1-13). Run by scripts/check-video.sh.
Item {
    id: root
    width: 1100
    height: 720

    // The German texts: they wrap and take the height the app gives them.
    readonly property QtObject texts: QtObject {
        property var german: ({})
        function t(key, args) {
            let text = german[key] || key
            for (const name in (args || {})) {
                text = text.replace("{" + name + "}", args[name])
            }
            return text
        }
    }
    readonly property QtObject ctl: QtObject {
        property string tuningJson: JSON.stringify([{ name: "E", midi: 28 }, { name: "A", midi: 33 },
                                                     { name: "D", midi: 38 }, { name: "G", midi: 43 }])
        property string tunerNote: ""
        property real tunerMidi: 0
        property real tunerCents: 0
        property bool tunerActive: false
        property bool loaded: false
        property real peakDb: -48
        property real rmsDb: -55
        property bool clipped: false
        // Quiet for seconds on a connected input: every line the advice can show at once.
        property string levelState: "quiet"
        property bool suggestLaptop: true
        property string inputState: "connected"
        property string inputDetail: "Scarlett Solo USB Analog Stereo"
        property string connection: "interface"
        function startTuner() { tunerActive = true }
        function stopTuner() { tunerActive = false }
        function changeConnection(c) {}
    }
    function applicationWindow() { return root }
    // As Main.qml: at least 16 on each side.
    function readingPad(pageWidth) { return Math.max(KanteStyle.unit(16), (pageWidth - KanteStyle.unit(1040)) / 2) }
    function show(name) {}

    Component {
        id: tunerPage
        Loader {
            width: root.width
            height: root.height
            source: Qt.resolvedUrl("../TunerPage.qml")
        }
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

        function open(width, height) {
            root.width = width
            root.height = height
            const loader = createTemporaryObject(tunerPage, root)
            verify(loader.item !== null, "TunerPage loads")
            waitForRendering(loader.item)
            return loader.item
        }

        function test_levelMarksAreNamed() {
            const legend = findChild(open(1100, 720), "levelLegend")
            verify(legend !== null && legend.visible, "no legend under the level meter")
        }

        // In very low windows the key pushed level and advice further out; the tool tip says it there.
        function test_legendNeedsRoom_data() {
            return [{ tag: "480x396", height: 396, legend: false }, { tag: "480x440", height: 440, legend: false },
                    { tag: "480x460", height: 460, legend: true }]
        }
        function test_legendNeedsRoom(row) {
            const page = open(480, row.height)
            const legend = findChild(page, "levelLegend")
            compare(legend.visible, row.legend)
            if (!row.legend) {
                return
            }
            wait(50)
            for (const part of Array.from(legend.parent.parent.parent.children)) {
                verify(part.mapToItem(page, 0, part.height).y <= page.height, "below the page")
            }
        }

        function test_levelStaysOnPage_data() {
            const rows = []
            for (const width of [480, 640, 1100]) {
                for (const height of [560, 600, 620, 639, 640, 680]) {
                    rows.push({ tag: width + "x" + height, width: width, height: height })
                }
            }
            // A long device name wraps the input line once more.
            rows.push({ tag: "480x640 long name", width: 480, height: 640,
                        input: "Family 17h/19h HD Audio Controller Analog Stereo (Built-in Audio)" })
            return rows
        }

        // With the key the meter is taller: level and advice in one column ran out of the page.
        // In two columns the tuner beside them must fit as well.
        function test_levelStaysOnPage(row) {
            root.ctl.inputDetail = row.input || "Scarlett Solo USB Analog Stereo"
            const page = open(row.width, row.height)
            const column = findChild(page, "levelLegend").parent.parent
            wait(50)
            for (const part of Array.from(column.parent.children)) {
                const over = part.mapToItem(page, 0, part.height).y - page.height
                verify(over <= 0, (part === column ? "level and advice end " : "the tuner ends ") + over + " px below the page")
            }
        }
    }
}
