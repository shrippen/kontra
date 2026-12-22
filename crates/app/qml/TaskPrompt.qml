import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import Kante

// What to play next, as the largest text on the page: read from a step away with the bass in
// hand (owner 22.12.). Below it how it stands, and the buttons.
ColumnLayout {
    id: prompt

    /// The task in words, e.g. "Play an A on the A string."
    property string task: ""
    /// How it stands, e.g. "Kontra is listening …".
    property string status: ""
    /// Answered: a check stands before the status.
    property bool solved: false
    default property alias actions: actionRow.data

    // Kante's heading, but not in capitals: "b" and "B" are different notes.
    readonly property font taskFont: {
        const heading = KanteStyle.headingFont(KanteStyle.defaultFont.pointSize * 2.8)
        heading.capitalization = Font.MixedCase
        return heading
    }
    readonly property real statusSize: KanteStyle.defaultFont.pointSize * 1.3

    function announce(text) {
        taskLabel.Accessible.announce(text)
    }

    spacing: KanteStyle.unit(8)
    Layout.fillHeight: false

    QQC2.Label {
        id: taskLabel
        objectName: "task"
        Layout.fillWidth: true
        wrapMode: Text.WordWrap
        text: prompt.task
        color: KanteStyle.strongTextColor
        font: prompt.taskFont
        Accessible.role: Accessible.StaticText
        Accessible.name: text
    }
    RowLayout {
        Layout.fillWidth: true
        spacing: KanteStyle.unit(8)
        KanteNoteMark {
            visible: prompt.solved
            noteState: "hit"
            Layout.preferredWidth: KanteStyle.unit(20)
            Layout.preferredHeight: KanteStyle.unit(20)
        }
        QQC2.Label {
            Layout.fillWidth: true
            wrapMode: Text.WordWrap
            text: prompt.status
            color: KanteStyle.textColor
            font.pointSize: prompt.statusSize
            Accessible.role: Accessible.StaticText
            Accessible.name: text
        }
        RowLayout {
            id: actionRow
            spacing: KanteStyle.unit(8)
        }
    }
}
