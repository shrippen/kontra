import QtQuick
import QtTest
import Kante
import ".."

// The summary loads after the page (review #303): loaded, it is still a card of at most
// 640 px in the middle, hides the page behind from screen readers and gives the keyboard back
// to play when closed (QA 28.10., P7). Run by scripts/check-video.sh.
Item {
    id: root
    width: 800
    height: 900

    // SummarySheet reads ctl and texts from the application window; keys stand for the texts,
    // the histogram's in English.
    readonly property QtObject texts: QtObject {
        readonly property var map: ({ "histogram.bin": "%1 to %2 %3: %4", "histogram.count": "%1 notes" })
        function t(key) { return map[key] || key }
    }
    readonly property QtObject ctl: QtObject {
        id: fake
        signal arrangementLoaded()
        property string summaryJson: JSON.stringify({
            hitRateText: "80 %", countsText: "8/10", probe: null, next: null,
            pocketText: "", tendencyText: "", spreadText: "", intonationText: "",
            counts: [1, 2, 3], firstBinMs: -10, binMs: 10, meanOffsetMs: 0,
            techniques: [], untoldText: "", hardestNotes: [], notes: [],
            hardestBars: [{ number: 2 }, { number: 3 }], hardestWindow: null,
            observation: { solid: false, text: "observe.text" }, recalibrateText: ""
        })
        function termJson(topic) { return "" }
        property bool playing: false
        property var asked: []
        function togglePlay() { asked = asked.concat(["play"]); playing = true }
        function startProbe() { asked = asked.concat(["probe"]) }
        property int densitySuggestion: 0
        property int density: 100
        property string mode: "song"
        function declineDensity() { asked = asked.concat(["decline"]); densitySuggestion = 0 }
        function changeDensity(percent, lock) { asked = asked.concat([percent + " " + lock]) }
        // As the app: rewind drops the run (marks and summary), back to the start does not.
        function rewind() {
            asked = asked.concat(["rewind"])
            summaryJson = ""
            arrangementLoaded()
        }
        function cue() { asked = asked.concat(["start"]) }
        // Bars 5–8 weak (LH-FOR-06).
        function songMap() {
            return JSON.stringify({ values: [1, 1, 0.9, 1, 0.4, 0.3, 0.5, 0.2], labels: ["1", "2", "3", "4", "5", "6", "7", "8"],
                                    tips: [], loop: null, played: true })
        }
    }
    function applicationWindow() { return root }
    // The page a button asked for.
    property string shownPage: ""
    function show(name) { shownPage = name }

    Column {
        id: behindItem
        KanteButton { id: play; text: "play" }
        KanteButton {
            id: outside
            text: "outside"
            // Each time the focus touched it.
            property int touched: 0
            onActiveFocusChanged: {
                if (activeFocus) {
                    touched++
                }
            }
        }
    }

    SummaryLayer {
        id: summaryLayer
        anchors.fill: parent
        returnTo: play
        behind: [behindItem]
    }

    TestCase {
        name: "SummaryLayer"
        when: windowShown

        // The next piece opens from outside the sheet (daily practice, N in a setlist): the
        // sheet covered it, empty (review #399).
        function test_closesWhenAPieceLoads() {
            summaryLayer.open()
            tryVerify(function() { return sheet() !== null && summaryLayer.shown })
            root.ctl.arrangementLoaded()
            compare(summaryLayer.shown, false)
            compare(behindItem.visible, true)
        }

        // The loaded sheet: the loader is the layer's child with an item.
        function sheet() {
            for (var i = 0; i < summaryLayer.children.length; i++) {
                var child = summaryLayer.children[i]
                if (child.item !== undefined && child.item !== null) {
                    return child.item
                }
            }
            return null
        }

        function test_loadedSheetKeepsItsPlace() {
            tryVerify(function() { return sheet() !== null }, 3000)
            var card = sheet()
            compare(card.returnTo, play)
            compare(card.behind.length, 1)
            summaryLayer.open()
            verify(card.width <= 640, "width " + card.width)
            fuzzyCompare(card.mapToItem(summaryLayer, 0, 0).x + card.width / 2, summaryLayer.width / 2, 1)
            verify(!behindItem.visible, "page behind still shown to screen readers")
            summaryLayer.close()
            tryVerify(function() { return play.activeFocus }, 2000)
        }

        // Once more from the summary: the way was "close", then "play".
        function test_againPlaysTheSameKind() {
            tryVerify(function() { return sheet() !== null }, 3000)
            const button = findChild(sheet(), "againButton")
            summaryLayer.open()
            mouseClick(button)
            verify(!summaryLayer.shown)
            compare(root.ctl.asked, ["play"])

            const summary = JSON.parse(root.ctl.summaryJson)
            summary.probe = { with: "", without: "", text: "" }
            root.ctl.summaryJson = JSON.stringify(summary)
            summaryLayer.open()
            mouseClick(button)
            compare(root.ctl.asked, ["play", "probe"])
        }

        // QA Q1-17: fewer notes came only after "close"; next to the advice it takes the offer
        // and starts the run anew.
        function test_fewerNotesStartsAnew() {
            tryVerify(function() { return sheet() !== null }, 3000)
            const before = root.ctl.summaryJson
            const summary = JSON.parse(before)
            summary.observation = { solid: false, fewer: true, text: "observe.text" }
            root.ctl.summaryJson = JSON.stringify(summary)
            root.ctl.densitySuggestion = 75
            root.ctl.asked = []
            summaryLayer.open()
            const button = findChild(sheet(), "fewerButton")
            verify(button !== null && button.visible)
            mouseClick(button)
            verify(!summaryLayer.shown)
            compare(root.ctl.asked, ["75 free", "rewind", "play"])

            // Without an offer there is no button.
            root.ctl.densitySuggestion = 0
            summaryLayer.open()
            verify(!button.visible)
            summaryLayer.close()
            root.ctl.summaryJson = before
        }

        // QA Q1-19: closed, the piece stands at its start, and the question passed by in the
        // summary does not come again on the page.
        function test_closeStartsOverAndDropsTheOffer() {
            tryVerify(function() { return sheet() !== null }, 3000)
            const before = root.ctl.summaryJson
            const summary = JSON.parse(before)
            summary.observation = { solid: false, fewer: true, text: "observe.text" }
            root.ctl.summaryJson = JSON.stringify(summary)
            root.ctl.playing = false
            root.ctl.densitySuggestion = 75
            summaryLayer.open()
            wait(0)
            root.ctl.asked = []
            summaryLayer.close()
            tryCompare(root.ctl, "asked", ["decline", "start"])
            // Review #446: the summary opens again, the marks stay (J-C5).
            compare(root.ctl.summaryJson, JSON.stringify(summary))

            // "More notes" was never offered in the summary: the page may still ask.
            root.ctl.summaryJson = before
            root.ctl.densitySuggestion = 75
            summaryLayer.open()
            root.ctl.asked = []
            summaryLayer.close()
            tryCompare(root.ctl, "asked", ["start"])

            // Play mode, too.
            root.ctl.mode = "play"
            summaryLayer.open()
            root.ctl.asked = []
            summaryLayer.close()
            tryCompare(root.ctl, "asked", ["start"])
            root.ctl.mode = "song"
            root.ctl.densitySuggestion = 0
        }
    }
}
