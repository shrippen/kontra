import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import Kante

// One line under the page while the daily practice runs (LH-LRN-22): where it stands, on to the
// next step, or end it. Main.qml places it.
Rectangle {
    id: bar

    // The DailyRound of the window.
    property var daily: null
    required property var texts

    color: KanteStyle.backgroundColor
    visible: daily !== null && daily.running
    height: line.implicitHeight + KanteStyle.unit(16)

    RowLayout {
        id: line
        anchors { left: parent.left; right: parent.right; verticalCenter: parent.verticalCenter; margins: KanteStyle.unit(12) }
        spacing: KanteStyle.unit(8)

        QQC2.Label {
            objectName: "dailyLine"
            Layout.fillWidth: true
            wrapMode: Text.WordWrap
            color: KanteStyle.strongTextColor
            text: bar.visible ? bar.texts.t("daily.line", { at: bar.daily.round.at, count: bar.daily.round.count,
                                                              title: bar.daily.round.step.title,
                                                              minutes: bar.daily.round.step.minutes }) : ""
            Accessible.name: text
        }
        KanteButton {
            objectName: "dailyNext"
            visible: bar.visible && !bar.daily.last
            text: bar.texts.t("daily.next")
            Accessible.name: bar.texts.t("daily.next")
            onClicked: bar.daily.next()
        }
        KanteButton {
            objectName: "dailyStop"
            text: bar.texts.t("daily.stop")
            Accessible.name: bar.texts.t("daily.stop")
            emphasis: KanteButton.Emphasis.Quiet
            onClicked: bar.daily.stop()
        }
    }
}
