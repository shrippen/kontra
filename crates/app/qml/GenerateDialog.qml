import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante

// A new piece from a style (LH-BIB-14): style, difficulty, key, length and a variant. The same
// choices always give the same piece; "Another variant" takes the next seed, so a piece that
// does not please can be swapped for a sibling. It opens with the choices of the last piece made.
KanteDialog {
    id: dialog

    required property var ctl
    required property var texts

    // Choices as the generator takes them (`ctl.generatePiece`).
    readonly property var styles: ["ballad", "pop", "rock", "funk", "shuffle"]
    readonly property var levels: ["easy", "medium", "hard"]
    readonly property var lengths: ["short", "normal", "long"]
    readonly property var keyNames: ["C", "C♯/D♭", "D", "E♭", "E", "F", "F♯", "G", "A♭", "A", "B♭", texts.t("exercises.key.b")]
    // A plain tempo; the workshop slows a piece down.
    readonly property int tempoBpm: 80
    property int style: 1
    property int level: 1
    property int key: 4
    property int length: 1
    // 0 is the plain piece, any other number a variant.
    property int variant: 0
    // Back from the wish: the choices stay as they were.
    property bool keepChoices: false

    // The piece was made and opened: the page goes to practice.
    signal generated()

    parent: QQC2.Overlay.overlay
    anchors.centerIn: parent
    modal: true
    size: KanteDialog.Size.Small
    title: texts.t("library.gen.title")
    standardButtons: QQC2.Dialog.Ok | QQC2.Dialog.Cancel
    // The core keeps the choice of the last piece made; a cancelled change is dropped here.
    onAboutToShow: {
        if (keepChoices) {
            keepChoices = false
            return
        }
        var last = JSON.parse(ctl.choicesJson()).piece
        style = styles.indexOf(last.style)
        level = levels.indexOf(last.level)
        key = last.key
        length = lengths.indexOf(last.length)
        variant = 0
        // A click on a segment ends its binding: without this it went on showing that choice.
        levelChoice.currentIndex = Qt.binding(function() { return dialog.level })
        lengthChoice.currentIndex = Qt.binding(function() { return dialog.length })
    }
    acceptText: texts.t("library.gen.make")
    onAccepted: {
        if (ctl.generatePiece(styles[style], levels[level], key, tempoBpm, variant, lengths[length])) {
            generated()
        }
    }

    // A piece from a wish in words (LH-BIB-16) instead of a style: PieceWish takes over.
    footerStart: [
        KanteButton {
            objectName: "wishButton"
            text: dialog.texts.t("library.gen.wish")
            emphasis: KanteButton.Emphasis.Quiet
            Accessible.name: dialog.texts.t("library.gen.wish")
            onClicked: {
                // Made while this dialog still shows: from a closed one it has no window.
                wish.active = true
                wish.item.open()
                dialog.close()
            }
        }
    ]
    ColumnLayout {
        anchors.fill: parent
        spacing: KanteStyle.unit(8)

        // Loaded at the first wish: the dialog needs the window's `ctl`. Inside the layout, so
        // the dialog keeps one content item.
        Loader {
            id: wish
            active: false
            sourceComponent: PieceWish {}
        }

        // The wish dismissed: the generator is back (QA round 2, Q2-18). Not after its piece or
        // the way to the provider settings (they close it), nor while a wish is being written.
        Connections {
            target: wish.item
            function onRejected() {
                if (!wish.item.asked) {
                    dialog.keepChoices = true
                    dialog.open()
                }
            }
        }

        KanteSettingRow {
            Layout.fillWidth: true
            title: dialog.texts.t("exercises.style")
            KanteComboBox {
                Accessible.name: dialog.texts.t("exercises.style")
                width: KanteStyle.unit(200)
                model: dialog.styles.map(function(s) { return dialog.texts.t("exercises.style." + s) })
                currentIndex: dialog.style
                onActivated: function(index) { dialog.style = index }
            }
        }
        KanteSettingRow {
            Layout.fillWidth: true
            title: dialog.texts.t("exercises.level")
            KanteSegmented {
                id: levelChoice
                objectName: "levelChoice"
                Accessible.name: dialog.texts.t("exercises.level")
                model: dialog.levels.map(function(l) { return dialog.texts.t("exercises.level." + l) })
                currentIndex: dialog.level
                onActivated: function(index) { dialog.level = index }
            }
        }
        KanteSettingRow {
            Layout.fillWidth: true
            title: dialog.texts.t("exercises.key")
            KanteComboBox {
                Accessible.name: dialog.texts.t("exercises.key")
                width: KanteStyle.unit(200)
                model: dialog.keyNames
                currentIndex: dialog.key
                onActivated: function(index) { dialog.key = index }
            }
        }
        KanteSettingRow {
            Layout.fillWidth: true
            title: dialog.texts.t("library.gen.length")
            KanteSegmented {
                id: lengthChoice
                objectName: "lengthChoice"
                Accessible.name: dialog.texts.t("library.gen.length")
                model: dialog.lengths.map(function(l) { return dialog.texts.t("library.gen.length." + l) })
                currentIndex: dialog.length
                onActivated: function(index) { dialog.length = index }
            }
        }
        KanteSettingRow {
            Layout.fillWidth: true
            title: dialog.texts.t("library.gen.variant")
            Row {
                spacing: KanteStyle.unit(8)
                // Nothing here changes its width when the variant changes, so "Another variant"
                // stays under the pointer for the next click, whether the row aligns left or
                // right (QA 13.11.: a second click hit the reset that appeared in its place).
                QQC2.Label {
                    anchors.verticalCenter: parent.verticalCenter
                    width: Math.max(plainWidth.width, numberedWidth.width)
                    text: dialog.variant === 0 ? dialog.texts.t("library.gen.variant.plain")
                        : dialog.texts.t("library.gen.variant.n", { n: dialog.variant })
                    color: KanteStyle.strongTextColor
                    TextMetrics { id: plainWidth; text: dialog.texts.t("library.gen.variant.plain") }
                    TextMetrics { id: numberedWidth; text: dialog.texts.t("library.gen.variant.n", { n: 99 }) }
                }
                KanteButton {
                    enabled: dialog.variant > 0
                    text: dialog.texts.t("library.gen.variant.plain")
                    emphasis: KanteButton.Emphasis.Quiet
                    onClicked: dialog.variant = 0
                }
                KanteButton {
                    objectName: "otherVariant"
                    text: dialog.texts.t("library.gen.other")
                    emphasis: KanteButton.Emphasis.Quiet
                    onClicked: dialog.variant += 1
                }
            }
        }
    }
}
