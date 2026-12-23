import QtQuick
import QtQuick.Controls as QQC2
import Kante

// The keyboard shortcuts over any page, on "?": nobody leaves a running piece for the settings
// to look one up.
KanteDialog {
    id: dialog

    required property var texts

    parent: QQC2.Overlay.overlay
    anchors.centerIn: parent
    modal: true
    size: KanteDialog.Size.Medium
    title: texts.t("keys.title")
    standardButtons: QQC2.Dialog.Close
    rejectText: texts.t("summary.close")

    KeysList {
        texts: dialog.texts
        anchors.left: parent.left
        anchors.right: parent.right
    }
}
