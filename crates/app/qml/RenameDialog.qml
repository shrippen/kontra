import QtQuick
import QtQuick.Controls as QQC2
import Kante

// The player's own name for a piece (LH-BIB-17); empty: the file's title again. A dialog, not a
// field in the row: reading a folder rebuilds the rows while the player types.
KanteDialog {
    id: dialog

    required property var texts
    // The library row being renamed.
    property var piece: ({ path: "", title: "", fileTitle: "" })

    signal renamed(string path, string name)

    function ask(row) {
        piece = row
        field.text = row.title
        open()
    }

    parent: QQC2.Overlay.overlay
    anchors.centerIn: parent
    modal: true
    size: KanteDialog.Size.Small
    title: texts.t("library.rename.title")
    standardButtons: QQC2.Dialog.Ok | QQC2.Dialog.Cancel
    acceptText: texts.t("library.rename")
    onOpened: {
        field.forceActiveFocus()
        field.selectAll()
    }
    onAccepted: renamed(String(piece.path), field.text)

    KanteTextField {
        id: field
        objectName: "rename"
        anchors.left: parent.left
        anchors.right: parent.right
        placeholderText: dialog.piece.fileTitle
        Accessible.name: dialog.texts.t("library.rename.edit", { title: dialog.piece.title })
        onAccepted: dialog.accept()
    }
}
