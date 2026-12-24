import QtQuick
import Kante

// The summary over the notes, covering them completely (QA P1/P4: the page showed through the
// card). The sheet loads in the background after the page; one asked for earlier opens when it
// is there.
Item {
    // Not "layer": every Item has a property of that name, and inside the loaded sheet it
    // hid this id (review #303).
    id: summaryLayer

    // What the sheet hands the keyboard back to, and what it hides meanwhile.
    property Item returnTo
    property var behind
    // How far the dimming reaches beyond this item, to the page's edge.
    property real bleed: 0
    readonly property bool shown: loader.item ? loader.item.visible : wanted
    property bool wanted: false

    function open() {
        if (loader.item) {
            loader.item.open()
            return
        }
        wanted = true
    }

    // Closed without going on to play: the piece stands at its start, and the offer of fewer
    // notes the summary showed is passed by (QA Q1-19). Play mode keeps its summary at hand.
    function settle() {
        const ctl = applicationWindow().ctl
        if (shown || ctl.playing) {
            return
        }
        const summary = JSON.parse(ctl.summaryJson || "null")
        if (summary && summary.observation && summary.observation.fewer === true && ctl.densitySuggestion < ctl.density) {
            ctl.declineDensity()
        }
        if (ctl.mode !== "play") {
            ctl.rewind()
        }
    }

    function close() {
        wanted = false
        if (loader.item) {
            loader.item.close()
        }
    }

    // A piece loaded anew has no summary yet, wherever it was opened from.
    Connections {
        target: applicationWindow().ctl
        function onArrangementLoaded() { summaryLayer.close() }
    }

    z: 5

    Rectangle {
        anchors.fill: parent
        anchors.margins: -summaryLayer.bleed
        visible: summaryLayer.shown
        color: Qt.rgba(KanteStyle.backgroundColor.r, KanteStyle.backgroundColor.g, KanteStyle.backgroundColor.b, 0.92)
        MouseArea { anchors.fill: parent; onClicked: summaryLayer.close() }
    }

    // Centred and sized by the sheet: a loader with a size of its own stretches what it loads.
    Loader {
        id: loader
        anchors.centerIn: parent
        asynchronous: true
        onLoaded: if (summaryLayer.wanted) item.open()
        sourceComponent: SummarySheet {
            width: Math.min(summaryLayer.width - KanteStyle.unit(40), KanteStyle.unit(640))
            height: Math.min(contentHeight, summaryLayer.height - KanteStyle.unit(24))
            // Closed, the keyboard goes on at play; it stayed on the hidden "close" (QA 28.10., P7).
            returnTo: summaryLayer.returnTo
            behind: summaryLayer.behind
            // Not when a glossary entry covers the page: then the loader hides too. Later, so a
            // button that goes on (again, fewer notes) has done so.
            onVisibleChanged: {
                if (!visible && loader.visible) {
                    Qt.callLater(summaryLayer.settle)
                }
            }
            // A blind probe repeats as one, everything else in the chosen mode.
            onAgain: {
                const probed = summary !== null && summary.probe !== null
                close()
                if (probed) {
                    ctl.startProbe()
                    return
                }
                ctl.togglePlay()
            }
            // The density offered for this run, taken from the start.
            onFewerNotes: {
                close()
                ctl.changeDensity(ctl.densitySuggestion, "free")
                ctl.rewind()
                ctl.togglePlay()
            }
            onPracticeBar: function(bar) { practiceBars(bar, bar) }
            onPracticeBars: function(from, to) {
                ctl.changeMode("workshop")
                ctl.loopBars(from, to)
                close()
            }
        }
    }
}
