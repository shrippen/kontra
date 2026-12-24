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
        property var map: ({})
        function t(key, args) {
            let text = map[key] || key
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
        function termJson(topic) { return JSON.stringify({ id: topic, title: topic, text: topic }) }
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

        property var catalogs: ({})
        function initTestCase() {
            for (const language of ["de", "en"]) {
                const request = new XMLHttpRequest()
                request.open("GET", Qt.resolvedUrl("../../../appcore/i18n/" + language + ".json"), false)
                request.send()
                catalogs[language] = JSON.parse(request.responseText)
            }
        }
        function init() { root.texts.map = catalogs.de }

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
                    { tag: "480x460", height: 460, legend: false },
                    // All strings tuned adds a button: the page at its tallest.
                    { tag: "480x500 done", height: 500, legend: false, done: true },
                    { tag: "480x550 done", height: 550, legend: true, done: true }]
        }
        function test_legendNeedsRoom(row) {
            const page = open(480, row.height)
            if (row.done) {
                page.done = [0, 1, 2, 3]
                wait(50)
            }
            const legend = findChild(page, "levelLegend")
            compare(legend.visible, row.legend)
            if (!row.legend) {
                return
            }
            wait(50)
            const flick = flickableOf(legend)
            verify(flick.contentHeight <= flick.height, "the page scrolls " + (flick.contentHeight - flick.height) + " px")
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

        function flickableOf(item) {
            for (let p = item.parent; p; p = p.parent) {
                if (p.contentY !== undefined) {
                    return p
                }
            }
            return null
        }

        // What `item` draws, in `target`'s coordinates; the gauge's readout can reach below it.
        function drawn(item, target) {
            const rect = item.childrenRect
            const right = Math.max(item.width, rect.x + rect.width)
            const bottom = Math.max(item.height, rect.y + rect.height)
            const at = item.mapToItem(target, 0, 0)
            return { x: at.x, y: at.y, right: at.x + right, bottom: at.y + bottom }
        }

        // The page's blocks from top to bottom: heading, strings, sentence, gauge, level, advice.
        function blocks(page) {
            const grid = findChild(page, "levelLegend").parent.parent.parent
            const shown = item => item.visible && item.width > 0 && item.height > 0
            return Array.from(grid.parent.children).filter(c => c !== grid && shown(c))
                .concat(Array.from(grid.children).filter(shown))
        }

        // The level meter's zone names that show lie beside each other.
        function zoneNamesApart(page) {
            const zones = findChild(page, "levelZones")
            const names = []
            for (const label of Array.from(zones.children)) {
                for (const text of Array.from(label.children)) {
                    if (label.visible && text.visible && text.text) {
                        names.push(drawn(text, zones))
                    }
                }
            }
            verify(names.length > 0, "no zone name found")
            names.sort((a, b) => a.x - b.x)
            for (let i = 1; i < names.length; i++) {
                verify(names[i - 1].right <= names[i].x + 1,
                       "zone names lie " + (names[i - 1].right - names[i].x) + " px over each other")
            }
        }

        // The narrowest meter: nothing but the input line under it, and a peak in the loud zone,
        // whose bold name needs the most room.
        function test_zoneNamesApart_data() {
            return [{ tag: "468x396", width: 468, height: 396 }, { tag: "468x600", width: 468, height: 600 },
                    { tag: "640x396", width: 640, height: 396 }, { tag: "1008x396", width: 1008, height: 396 }]
        }
        function test_zoneNamesApart(row) {
            // Kante's own type, as the app shows it: the system font of a test run is narrower.
            const kind = KanteStyle.kind
            KanteStyle.kind = KanteStyle.Kind.Kante
            root.ctl.suggestLaptop = false
            root.ctl.levelState = "good"
            root.ctl.peakDb = -2
            root.ctl.rmsDb = -8
            try {
                const page = open(row.width, row.height)
                wait(50)
                zoneNamesApart(page)
            } finally {
                KanteStyle.kind = kind
                root.ctl.suggestLaptop = true
                root.ctl.levelState = "quiet"
                root.ctl.peakDb = -48
                root.ctl.rmsDb = -55
            }
        }

        // The string buttons, each at its full size.
        function stringButtons(page, count) {
            const all = item => [item].concat(...Array.from(item.children).map(all))
            const found = all(blocks(page)[1]).filter(box => box.choose !== undefined)
            compare(found.length, count)
            for (const box of found) {
                verify(box.width >= KanteStyle.unit(72) && box.height >= KanteStyle.unit(56),
                       "a string button shrank to " + box.width + "x" + box.height)
            }
        }

        function button(item, text) {
            if (item.visible && item.text === text && item.clicked !== undefined) {
                return item
            }
            for (const child of Array.from(item.children)) {
                const found = button(child, text)
                if (found) {
                    return found
                }
            }
            return null
        }

        // Every string count in each size, language and view.
        function lowRows(language, width, height) {
            const rows = []
            for (const view of ["guided", "done", "chromatic"]) {
                for (const count of [4, 5, 6]) {
                    rows.push({ tag: [language, width + "x" + height, view, count].join(" "),
                                language: language, width: width, height: height, view: view, count: count })
                }
            }
            return rows
        }

        function test_lowWindow_data() {
            let rows = []
            // 468x396 is the smallest window (Main.qml); 320 is lower still.
            for (const language of ["de", "en"]) {
                for (const width of [468, 640, 758, 1008]) {
                    for (const height of [320, 396, 440]) {
                        rows = rows.concat(lowRows(language, width, height))
                    }
                }
            }
            return rows
        }

        // #427: below about 440 px the content ran out of the page or lay over itself. Now all of
        // it is reached by scrolling, also by keyboard.
        function test_lowWindow(row) {
            root.texts.map = catalogs[row.language]
            root.ctl.tunerNote = "E1"
            root.ctl.tunerMidi = 28
            const four = root.ctl.tuningJson
            // As Core tunes them: 5 adds the low B, 6 the high C too.
            const open5 = [["B", 23], ["E", 28], ["A", 33], ["D", 38], ["G", 43], ["C", 48]]
            const strings = row.count === 4 ? open5.slice(1, 5) : open5.slice(0, row.count)
            root.ctl.tuningJson = JSON.stringify(strings.map(s => ({ name: s[0], midi: s[1] })))
            try {
                const page = open(row.width, row.height)
                page.guided = row.view !== "chromatic"
                if (row.view === "done") {
                    page.done = strings.map((s, i) => i)
                }
                wait(50)
                if (page.guided) {
                    stringButtons(page, row.count)
                }
                const parts = blocks(page)
                const flick = flickableOf(parts[0])
                const area = flick ? flick.contentItem : page
                const height = flick ? flick.contentHeight : page.height
                const rects = parts.map(part => drawn(part, area))
                for (let i = 0; i < rects.length; i++) {
                    const r = rects[i]
                    verify(r.y >= -1 && r.bottom <= height + 1, "part " + i + " ends at " + r.bottom + " of " + height)
                    const at = drawn(parts[i], page)
                    verify(at.x >= -1 && at.right <= page.width + 1, "part " + i + " ends at x " + at.right)
                    for (let j = 0; j < i; j++) {
                        const o = rects[j]
                        const over = Math.min(r.bottom, o.bottom) - Math.max(r.y, o.y)
                        const across = Math.min(r.right, o.right) - Math.max(r.x, o.x)
                        verify(over <= 1 || across <= 1, "part " + i + " lies " + over + " px over part " + j)
                    }
                }

                // Tab to the last button scrolls it into view (P7).
                const use = button(page, root.texts.t("advice.laptop.use"))
                verify(use !== null)
                use.forceActiveFocus(Qt.TabFocusReason)
                const at = use.mapToItem(page, 0, 0)
                verify(at.y >= 0 && at.y + use.height <= page.height, "the focused button is at " + at.y)
            } finally {
                root.ctl.tunerNote = ""
                root.ctl.tunerMidi = 0
                root.ctl.tuningJson = four
            }
        }
    }
}
