import QtQuick
import QtTest
import org.kde.kirigami as Kirigami
import Kante
import ".."

// Back from the glossary entry a "?" in the run summary opened (QA Q1-16, LH-LRN-09): the
// details stay open, scrolled as before, with the focus on the "?". A new summary starts short
// again. Run by scripts/check-video.sh.
Item {
    id: root
    width: 800
    height: 480

    readonly property QtObject texts: QtObject {
        readonly property var map: ({ "histogram.bin": "%1 to %2 %3: %4", "histogram.count": "%1 notes" })
        function t(key) { return map[key] || key }
    }
    readonly property QtObject ctl: QtObject {
        property string summaryJson: JSON.stringify({
            hitRateText: "80 %", countsText: "8/10", probe: null, next: null,
            pocketText: "", tendencyText: "", spreadText: "spread.text", intonationText: "",
            counts: [1, 2, 3], firstBinMs: -10, binMs: 10, meanOffsetMs: 0,
            techniques: [], untoldText: "", hardestNotes: [], notes: [],
            hardestBars: [{ number: 2 }, { number: 3 }], hardestWindow: null,
            observation: { solid: false, text: "observe.text" }, recalibrateText: ""
        })
        function termJson(topic) { return JSON.stringify({ id: topic, title: topic, text: topic }) }
        property bool playing: false
        property bool simpleView: true
        function songMap() {
            return JSON.stringify({ values: [1, 0.4], labels: ["1", "2"], tips: [], loop: null, played: true })
        }
    }
    function applicationWindow() { return root }

    // As Main.qml: remember, then open the entry as a layer.
    function glossary(id) {
        back.save()
        stack.layers.push(entryPage)
    }

    Kirigami.PageRow {
        id: stack
        anchors.fill: parent
        initialPage: Kirigami.Page {
            KanteButton { id: play; text: "play" }
            SummarySheet {
                id: sheet
                width: 600
                height: 320
                returnTo: play
                behind: []
            }
        }
    }

    GlossaryReturn { id: back; pageStack: stack }

    Component {
        id: entryPage
        Kirigami.Page {
            KanteButton { text: "back"; Component.onCompleted: forceActiveFocus(Qt.TabFocusReason) }
        }
    }

    TestCase {
        name: "SummaryReturn"
        when: windowShown

        function focused() { return root.Window.activeFocusItem }

        // The first visible item below `item` matching `test`.
        function seek(item, test) {
            if (item.visible && test(item)) {
                return item
            }
            for (var i = 0; i < item.children.length; i++) {
                var found = seek(item.children[i], test)
                if (found) {
                    return found
                }
            }
            return null
        }

        function test_backAsItWas() {
            sheet.open()
            // The focus trap has moved the keyboard in.
            wait(100)
            const more = findChild(sheet, "moreButton")
            more.click()
            const tip = seek(sheet, item => item.topic === "summary.spread")
            const flick = seek(sheet, item => item.contentY !== undefined)
            verify(tip !== null && flick !== null)
            flick.contentY = 60
            tip.forceActiveFocus(Qt.TabFocusReason)

            keyClick(Qt.Key_Space)
            tryCompare(stack.layers, "depth", 2)
            tryVerify(function() { return !sheet.visible })
            stack.layers.pop()
            tryVerify(function() { return sheet.visible })
            // What is queued on the way back has run.
            wait(100)
            verify(more.checked, "the details stay open")
            compare(flick.contentY, 60)
            verify(focused() === tip, "back on the ?, focus on " + focused())

            sheet.close()
            sheet.open()
            verify(!more.checked, "short again after the next run")
            tryVerify(function() { return focused() !== tip })
            sheet.close()
        }
    }
}
