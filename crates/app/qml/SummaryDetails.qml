import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import Kante

// The run in figures, below the result and its one advice in `SummarySheet`: timing, techniques,
// where the piece stands, the hardest bars and every note.
ColumnLayout {
    id: details

    readonly property var texts: applicationWindow().texts
    required property var summary
    /** Height of the view it scrolls in. */
    required property real viewHeight

    signal practiceBar(int bar)
    signal practiceBars(int from, int to)

    function refresh() { map.refresh() }

    spacing: KanteStyle.unit(12)

    // "?" at pocket and spread (LH-LRN-09), when the line names them.
    RowLayout {
        Layout.fillWidth: true
        spacing: KanteStyle.unit(4)
        QQC2.Label {
            Layout.fillWidth: true
            wrapMode: Text.WordWrap
            text: details.summary ? [details.summary.pocketText, details.summary.tendencyText, details.summary.spreadText, details.summary.intonationText].filter(function(t) { return t !== "" }).join(" · ") : ""
            color: KanteStyle.textColor
        }
        TermTip { topic: details.summary && details.summary.pocketText !== "" ? "summary.pocket" : "" }
        TermTip { topic: details.summary && details.summary.spreadText !== "" ? "summary.spread" : "" }
    }
    // Intonation per string and position (LH-BEW-12), one line each.
    QQC2.Label {
        Layout.fillWidth: true
        readonly property var parts: details.summary && details.summary.intonationParts ? details.summary.intonationParts : []
        visible: parts.length > 0
        wrapMode: Text.WordWrap
        text: parts.join("\n")
        color: KanteStyle.mutedTextColor
    }
    // Notes on another string than the tab's (R7): feedback, not part of the score.
    QQC2.Label {
        Layout.fillWidth: true
        visible: text !== ""
        wrapMode: Text.WordWrap
        text: details.summary && details.summary.stringsText ? details.summary.stringsText : ""
        color: KanteStyle.mutedTextColor
    }
    // Notes the tab wants stopped (LH-BEW-10): how many were muted in time.
    QQC2.Label {
        Layout.fillWidth: true
        visible: text !== ""
        wrapMode: Text.WordWrap
        text: details.summary && details.summary.mutingText ? details.summary.mutingText : ""
        color: KanteStyle.mutedTextColor
    }
    KanteTimingHistogram {
        objectName: "timingChart"
        // No note hit: no time to show (QA 14.11., J-C12).
        visible: counts.some(function(n) { return n > 0 })
        Layout.fillWidth: true
        // Lower on low screens, so the hardest bars stay in view.
        Layout.preferredHeight: Math.min(KanteStyle.unit(180), Math.max(KanteStyle.unit(100), details.viewHeight * 0.3))
        counts: details.summary ? details.summary.counts : []
        firstBinMs: details.summary ? details.summary.firstBinMs : -100
        binMs: details.summary ? details.summary.binMs : 10
        // Null from too few hits: no mean line.
        meanMs: details.summary && details.summary.meanOffsetMs !== null ? details.summary.meanOffsetMs : NaN
        earlyText: texts.t("result.early")
        lateText: texts.t("result.late")
        meanText: texts.t("histogram.mean")
        countText: texts.t("histogram.count")
        binText: texts.t("histogram.bin")
        axisTitle: texts.t("histogram.axis")
        accessibleName: texts.t("histogram.name")
    }
    // Techniques apart from the hit rate (LH-BEW-06, round 9): sign and count per technique;
    // all played shows a framed sign, otherwise a struck one (shape, not colour alone).
    readonly property var techniques: details.summary && details.summary.techniques ? details.summary.techniques : []
    readonly property string untold: details.summary && details.summary.untoldText ? details.summary.untoldText : ""
    KanteSectionLabel {
        text: texts.t("summary.techniques")
        visible: details.techniques.length > 0 || details.untold !== ""
    }
    Flow {
        Layout.fillWidth: true
        visible: details.techniques.length > 0
        spacing: KanteStyle.unit(16)
        Repeater {
            model: details.techniques
            delegate: RowLayout {
                required property var modelData
                spacing: KanteStyle.unit(6)
                KanteTechniqueMark {
                    Layout.preferredHeight: KanteStyle.unit(18)
                    Layout.preferredWidth: implicitWidth
                    technique: modelData.technique
                    result: modelData.played === modelData.judged ? "played" : "other"
                }
                QQC2.Label {
                    text: modelData.text
                    color: KanteStyle.textColor
                }
                TermTip { topic: "technique." + modelData.technique }
            }
        }
    }
    QQC2.Label {
        Layout.fillWidth: true
        visible: details.techniques.length > 0 || details.untold !== ""
        wrapMode: Text.WordWrap
        text: [details.techniques.length > 0 ? texts.t("summary.techniques.note") : "", details.untold].filter(function(t) { return t !== "" }).join(" ")
        color: KanteStyle.mutedTextColor
    }

    // Where the piece stands after this run (LH-FOR-06); dragging practises those bars.
    SongMap {
        id: map
        Layout.fillWidth: true
        onChosen: (from, to) => details.practiceBars(from, to)
    }

    KanteSectionLabel {
        text: texts.t("summary.hardest")
        visible: details.summary && details.summary.hardestBars.length > 0
    }
    // The densest stretch of misses in one click (ROADMAP F2); "Again" leads.
    KanteButton {
        id: hardestWindow
        readonly property var bars: details.summary ? details.summary.hardestWindow : null
        visible: !!bars
        text: bars ? bars.text : ""
        onClicked: details.practiceBars(bars.from, bars.to)
    }
    Flow {
        Layout.fillWidth: true
        spacing: KanteStyle.unit(8)
        Repeater {
            model: details.summary ? details.summary.hardestBars : []
            delegate: KanteButton {
                required property var modelData
                text: texts.t("summary.practice.bar", { bar: modelData.number })
                onClicked: details.practiceBar(modelData.index)
            }
        }
    }

    // Per note (LH-BEW-01): the hardest notes, and on request every note, with timing and cents.
    KanteSectionLabel {
        text: texts.t("summary.hardest.notes")
        visible: details.summary && details.summary.hardestNotes.length > 0
    }
    Repeater {
        model: details.summary ? details.summary.hardestNotes : []
        delegate: noteRow
    }
    KanteButton {
        id: allNotes
        visible: details.summary && details.summary.notes.length > 0
        checkable: true
        emphasis: KanteButton.Emphasis.Quiet
        text: texts.t("summary.all.notes", { n: details.summary ? details.summary.notes.length : 0 })
    }
    Repeater {
        model: allNotes.checked && details.summary ? details.summary.notes : []
        delegate: noteRow
    }

    Component {
        id: noteRow
        RowLayout {
            required property var modelData
            Layout.fillWidth: true
            spacing: KanteStyle.unit(8)
            Accessible.role: Accessible.StaticText
            Accessible.name: modelData.text
            KanteNoteMark {
                Layout.preferredWidth: KanteStyle.unit(14)
                Layout.preferredHeight: KanteStyle.unit(14)
                noteState: modelData.state
            }
            QQC2.Label {
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                text: modelData.text
                color: KanteStyle.textColor
            }
        }
    }
}
