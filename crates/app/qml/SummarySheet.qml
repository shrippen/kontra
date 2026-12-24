import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// Evaluation after a run (LH-BEW-03): hit rate, timing tendency, histogram, hardest bars.
// Shown in the page over the notes (not a window dialog), so it is part of screenshots.
KanteCard {
    id: sheet

    readonly property var ctl: applicationWindow().ctl
    readonly property var texts: applicationWindow().texts
    readonly property var summary: ctl.summaryJson !== "" ? JSON.parse(ctl.summaryJson) : null

    signal practiceBar(int bar)
    signal practiceBars(int from, int to)
    signal again()
    signal fewerNotes()

    // A new summary starts short and at the top (#427), the keyboard on "close" (QA 27.10., P7).
    // Covered by a glossary entry and back, it is as it was left (QA Q1-16).
    property Item kept: closeButton
    function open() {
        more.checked = false
        flick.contentY = 0
        kept = closeButton
        visible = true
    }
    readonly property Item focused: trap.focusItem
    onFocusedChanged: {
        if (focused && trap.inside(focused)) {
            kept = focused
        }
    }
    onVisibleChanged: {
        if (visible) {
            details.refresh()
            trap.firstStop().forceActiveFocus(Qt.TabFocusReason)
        }
    }
    function close() { visible = false }
    // Tab stays in the sheet while it is open; closed, the focus goes to `returnTo`. What lies
    // in `behind` is hidden meanwhile, also for screen readers (QA 28.10., P7).
    property alias returnTo: trap.returnTo
    property alias behind: trap.behind
    KanteFocusTrap {
        id: trap
        area: sheet
        first: sheet.kept ? sheet.kept : closeButton
        behindMode: KanteFocusTrap.Behind.Hide
    }

    visible: false
    barColor: KanteStyle.accentColor
    color: KanteStyle.backgroundColor
    borderColor: KanteStyle.frameColor
    // Sizes come from the content's implicit size; the content is placed, not anchored to fill,
    // so the card's size never feeds back into it.
    readonly property real contentHeight: content.implicitHeight + KanteStyle.unit(32)

    // Scrolls when the screen is lower than the content (beamer at 150 %).
    Flickable {
        id: flick
        x: KanteStyle.unit(16)
        y: KanteStyle.unit(16)
        width: sheet.width - KanteStyle.unit(32)
        height: sheet.height - KanteStyle.unit(32)
        contentWidth: width
        contentHeight: content.implicitHeight
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        QQC2.ScrollBar.vertical: QQC2.ScrollBar { id: vbar; policy: flick.contentHeight > flick.height ? QQC2.ScrollBar.AlwaysOn : QQC2.ScrollBar.AsNeeded }

    ColumnLayout {
        id: content
        // Room for the scroll bar: on a beamer it covered "Close" (QA 13.10.).
        width: flick.width - (flick.contentHeight > flick.height ? vbar.width + KanteStyle.unit(8) : 0)
        spacing: KanteStyle.unit(12)

        RowLayout {
            Layout.fillWidth: true
            KanteHeading { text: texts.t("summary.title"); Layout.fillWidth: true }
            KanteButton { id: closeButton; text: texts.t("summary.close"); emphasis: KanteButton.Emphasis.Quiet; onClicked: sheet.close() }
            KanteButton { objectName: "againButton"; text: texts.t("summary.again"); emphasis: KanteButton.Emphasis.Primary; onClicked: sheet.again() }
        }

        // A lesson's goal (LH-LRN-20): pure instruction shows no figure, never "0 %".
        readonly property var goal: sheet.summary && sheet.summary.goal ? sheet.summary.goal : null
        CountKpi {
            Layout.fillWidth: true
            value: !sheet.summary ? "" : content.goal && content.goal.none ? texts.t("summary.goal.none") : sheet.summary.hitRateText
            label: !sheet.summary ? "" : content.goal && content.goal.none ? texts.t("summary.goal.none.text") : sheet.summary.countsText
        }
        QQC2.Label {
            Layout.fillWidth: true
            visible: content.goal !== null && !content.goal.none
            wrapMode: Text.WordWrap
            color: KanteStyle.strongTextColor
            text: content.goal && content.goal.text ? content.goal.text : ""
        }

        // The one thing to hear from this run (LH-BEW-09); none for a short run. A lean that may
        // be the latency says so in the same hint, with the way to calibrate, never a correction
        // (LH-EIN-14).
        readonly property var observation: sheet.summary ? sheet.summary.observation : null
        readonly property string recalibrate: sheet.summary && sheet.summary.recalibrateText ? sheet.summary.recalibrateText : ""
        KanteCallout {
            Layout.fillWidth: true
            visible: (content.observation !== null && content.observation !== undefined) || content.recalibrate !== ""
            kind: content.observation && content.observation.solid && content.recalibrate === "" ? KanteCallout.Kind.Ok : KanteCallout.Kind.Info
            autoHide: false
            text: [content.observation ? content.observation.text : "", content.recalibrate].filter(function(t) { return t !== "" }).join(" ")
            // The advice "fewer notes", taken here: "again" would pass it by (QA Q1-17).
            KanteButton {
                objectName: "fewerButton"
                visible: !!content.observation && content.observation.fewer === true && sheet.ctl.densitySuggestion > 0
                text: texts.t("summary.fewer.button")
                onClicked: sheet.fewerNotes()
            }
            KanteButton {
                visible: content.recalibrate !== ""
                // No note on the latency: typed in or never measured, nothing to do "again".
                text: texts.t(sheet.ctl.latencyNote === "" ? "summary.calibrate.button" : "summary.recalibrate.button")
                // To the settings: the calibration there says how it goes before it starts.
                onClicked: {
                    sheet.close()
                    applicationWindow().show("settings")
                }
            }
        }

        // A string evenly out of tune (LH-TUN-05), with the way to the tuner.
        readonly property string detuned: sheet.summary && sheet.summary.detunedText ? sheet.summary.detunedText : ""
        KanteCallout {
            Layout.fillWidth: true
            visible: content.detuned !== ""
            kind: KanteCallout.Kind.Info
            autoHide: false
            text: content.detuned
            KanteButton {
                text: texts.t("summary.detuned.button")
                onClicked: {
                    sheet.close()
                    applicationWindow().show("tuner")
                }
            }
        }

        // Blind probe (DIDAKTIK I1): without help next to the workshop with notes, in figures and
        // a sentence (not colour alone).
        readonly property var probe: sheet.summary ? sheet.summary.probe : null
        KanteSectionLabel {
            visible: content.probe !== null
            text: texts.t("probe.title")
        }
        // Without a workshop run to compare the hit rate above says it all; only the sentence.
        RowLayout {
            Layout.fillWidth: true
            visible: content.probe !== null && content.probe["with"] !== ""
            spacing: KanteStyle.unit(32)
            KanteKpi {
                value: content.probe ? content.probe["with"] : ""
                label: texts.t("probe.with.label")
            }
            KanteKpi {
                value: content.probe ? content.probe.without : ""
                label: texts.t("probe.without.label")
            }
            Item { Layout.fillWidth: true }
        }
        QQC2.Label {
            Layout.fillWidth: true
            visible: content.probe !== null
            wrapMode: Text.WordWrap
            text: content.probe ? content.probe.text : ""
            color: KanteStyle.textColor
        }

        // The exercise sits now (P1): the next one of the plan, one click away.
        KanteHintCard {
            Layout.fillWidth: true
            id: nextCard
            readonly property var upcoming: sheet.summary ? sheet.summary.next : null
            visible: upcoming !== null
            tier: KanteHintCard.Tier.Green
            tierText: texts.t("summary.next.tier")
            meta: upcoming ? upcoming.level : ""
            titleText: upcoming ? upcoming.title : ""
            text: texts.t("summary.next.text")
            KanteButton {
                text: texts.t("summary.next.play")
                emphasis: KanteButton.Emphasis.Primary
                onClicked: {
                    var path = nextCard.upcoming.path
                    sheet.close()
                    applicationWindow().openPiece(path)
                }
            }
        }
        // A beginner reads the result and one advice; the figures wait for a click (QA Q1-04).
        KanteButton {
            id: more
            objectName: "moreButton"
            visible: ctl.simpleView
            checkable: true
            emphasis: KanteButton.Emphasis.Quiet
            text: texts.t("summary.more")
        }
        SummaryDetails {
            id: details
            objectName: "summaryDetails"
            Layout.fillWidth: true
            visible: !ctl.simpleView || more.checked
            summary: sheet.summary
            viewHeight: flick.height
            onPracticeBar: bar => sheet.practiceBar(bar)
            onPracticeBars: (from, to) => sheet.practiceBars(from, to)
        }
    }
    }
}
