import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import Kante

// The last seven days on the start page: what today holds in words, then a bar per day. No
// target line and no gap named: a day without playing is no debt (DIDAKTIK).
ColumnLayout {
    id: week

    required property var texts
    // Kontra's language, "de" or "en".
    property string language
    // Minutes per local day, oldest first, today last.
    property var minutes: []
    readonly property real today: minutes.length > 0 ? minutes[minutes.length - 1] : 0

    // "22.12." for the day `age` days ago.
    function dayText(age) {
        const day = new Date()
        day.setDate(day.getDate() - age)
        return day.getDate() + "." + (day.getMonth() + 1) + "."
    }

    spacing: KanteStyle.unit(8)

    QQC2.Label {
        objectName: "today"
        Layout.fillWidth: true
        wrapMode: Text.WordWrap
        color: KanteStyle.textColor
        text: week.today <= 0 ? week.texts.t("home.today.none")
            : week.today < 1 ? week.texts.t("home.today.under")
            : week.texts.t("home.today.some", { minutes: Math.round(week.today) })
    }
    KanteBarChart {
        // The decimal sign of Kontra's language, not the system's (review #453).
        locale: Qt.locale(week.language)
        Layout.fillWidth: true
        Layout.preferredHeight: KanteStyle.unit(130)
        values: week.minutes.map(function(m) { return Math.round(m * 10) / 10 })
        labels: week.minutes.map(function(m, i) { return week.dayText(week.minutes.length - 1 - i) })
        highlight: week.minutes.length - 1
        axis: true
        unit: " min"
        axisTitle: week.texts.t("progress.axis.minutes")
        Accessible.name: week.texts.t("home.week.days")
    }
}
