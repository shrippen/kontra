import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import Kante

// The goal of the loaded exercise in words, with "?" to the term behind it (LH-LRN-09), right
// after the text also when it wraps.
RowLayout {
    id: line

    property string goal: ""

    spacing: KanteStyle.unit(8)

    QQC2.Label {
        text: line.goal
        color: KanteStyle.mutedTextColor
        wrapMode: Text.WordWrap
        Layout.fillWidth: true
        Layout.maximumWidth: Math.ceil(implicitWidth)
    }
    TermTip {
        topic: line.goal !== "" ? applicationWindow().ctl.loadedGoalTopic() : ""
    }
    Item { Layout.fillWidth: true }
}
