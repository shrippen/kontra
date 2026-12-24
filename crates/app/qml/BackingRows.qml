import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import Kante

// The practice page's rows about the recording: backing track, its bass, loading.
ColumnLayout {
    id: backingRows

    /// The practice page: its stems, views and dialogs.
    required property var practice
    readonly property var ctl: applicationWindow().ctl
    readonly property var texts: applicationWindow().texts

    // Without a row it takes no spacing either.
    visible: !practice.presenting && (ctl.backingName !== "" && !practice.simple || practice.stems.state !== "none"
        || ctl.backingLoading)
    spacing: KanteStyle.unit(10)
    Layout.fillHeight: false

    // Backing track (LH-WIE-01): chosen per piece, stretched with the speed.
    RowLayout {
        Layout.fillWidth: true
        visible: !practice.presenting && ctl.backingName !== "" && !practice.simple
        spacing: KanteStyle.unit(8)
        KanteHud { fullText: texts.t("backing.title"); color: KanteStyle.mutedTextColor }
        QQC2.Label {
            Layout.fillWidth: true
            elide: Text.ElideMiddle
            text: ctl.backingName !== "" ? ctl.backingName : texts.t("backing.none")
            color: ctl.backingName !== "" ? KanteStyle.textColor : KanteStyle.mutedTextColor
        }
        KanteButton {
            text: texts.t("backing.other")
            emphasis: KanteButton.Emphasis.Quiet
            onClicked: practice.openBacking()
        }
        KanteButton {
            visible: ctl.backingName !== ""
            text: texts.t("backing.align")
            emphasis: KanteButton.Emphasis.Quiet
            onClicked: practice.openAlign()
        }
        KanteButton {
            visible: ctl.backingName !== ""
            text: texts.t("backing.remove")
            emphasis: KanteButton.Emphasis.Quiet
            onClicked: ctl.chooseBacking("")
        }

    }

    // Without the recording's bass (LH-BIB-09, round 9): Demucs does it once, if installed;
    // without it "without bass" is greyed out and the tip says how to install it. While it
    // runs: progress, time left, cancel; once separated: switch at once, or delete the file.
    RowLayout {
        id: stemsRow
        Layout.fillWidth: true
        visible: !practice.presenting && practice.stems.state !== "none"
        spacing: KanteStyle.unit(8)
        readonly property bool running: practice.stems.state === "running"
        readonly property int chosen: practice.stems.state === "on" || running ? 1 : 0
        KanteHud { fullText: texts.t("stems.title"); color: KanteStyle.mutedTextColor }
        KanteSegmented {
            id: stemsChoice
            Accessible.name: texts.t("stems.title")
            model: [texts.t("stems.original"), texts.t("stems.without")]
            tooltips: [texts.t("stems.original.hint"),
                practice.stems.available ? texts.t("stems.without.hint") : texts.t("stems.without.missing")]
            // A song separated before plays without bass even without Demucs.
            disabledIndexes: practice.stems.available || practice.stems.cached ? [] : [1]
            currentIndex: stemsRow.chosen
            // A click replaces the binding; the state comes from Kontra (failed, busy).
            onActivated: function(index) {
                if (stemsRow.running && index === 0)
                    ctl.cancelStems()
                else
                    ctl.removeBass(index === 1)
                currentIndex = Qt.binding(function() { return stemsRow.chosen })
            }
        }
        KanteProgressBar {
            visible: stemsRow.running
            Layout.preferredWidth: KanteStyle.unit(120)
            value: practice.stems.progress || 0
            // Before the first progress Demucs loads its model.
            indeterminate: value <= 0
            Accessible.role: Accessible.ProgressBar
            Accessible.name: texts.t("stems.progress")
        }
        QQC2.Label {
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            text: practice.stems.text || ""
            color: practice.stems.state === "failed" ? KanteStyle.negativeTextColor : KanteStyle.mutedTextColor
        }
        KanteButton {
            visible: stemsRow.running
            text: texts.t("stems.cancel")
            emphasis: KanteButton.Emphasis.Quiet
            onClicked: ctl.cancelStems()
        }
        KanteButton {
            visible: practice.stems.cached === true && !stemsRow.running
            text: texts.t("stems.delete")
            emphasis: KanteButton.Emphasis.Quiet
            Accessible.description: practice.stems.deleteText || ""
            QQC2.ToolTip.text: practice.stems.deleteText || ""
            QQC2.ToolTip.visible: hovered
            QQC2.ToolTip.delay: 500
            onClicked: ctl.forgetStems()
        }
        KanteButton {
            visible: !practice.stems.available
            text: texts.t("stems.retry")
            emphasis: KanteButton.Emphasis.Quiet
            onClicked: ctl.refreshStems()
        }
        // Failed: Demucs' words; without Demucs: how to install it; else where the files go.
        KanteInfoTip {
            readonly property bool failed: practice.stems.state === "failed"
            term: failed ? texts.t("stems.why")
                : practice.stems.available ? texts.t("stems.where.title") : texts.t("stems.install.title")
            info: failed ? practice.stems.detail || ""
                : practice.stems.available ? practice.stems.cacheText || "" : practice.stems.installText || ""
            accessibleName: term
        }
    }

    // The backing track is decoded in the background; play waits for it (QA 27.10., J2).
    RowLayout {
        Layout.fillWidth: true
        visible: !practice.presenting && ctl.backingLoading
        spacing: KanteStyle.unit(8)
        KanteLoader { running: parent.visible }
        QQC2.Label {
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            text: texts.t("backing.loading")
            color: KanteStyle.mutedTextColor
            Accessible.role: Accessible.StaticText
            Accessible.name: text
        }
    }
}
