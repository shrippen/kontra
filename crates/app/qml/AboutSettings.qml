import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import Kante

// Settings, about (LH-NF-11): Kontra's licence and every library inside it.
KanteSettingGroup {
    id: about

    required property var ctl
    required property var texts
    readonly property var licences: JSON.parse(ctl.licencesJson())
    // Kontra, Qt and KDE Frameworks: the first entries of the licence list.
    readonly property int mainLicences: 3

    title: texts.t("about.title")
    countText: ""

    QQC2.Label {
        Layout.fillWidth: true
        wrapMode: Text.WordWrap
        color: KanteStyle.textColor
        text: texts.t("about.text")
    }
    QQC2.Label {
        Layout.fillWidth: true
        wrapMode: Text.WordWrap
        color: KanteStyle.textColor
        text: texts.t("about.vst")
    }
    GridLayout {
        Layout.fillWidth: true
        columns: 2
        columnSpacing: KanteStyle.unit(16)
        rowSpacing: KanteStyle.unit(2)
        Accessible.name: texts.t("about.title")
        Repeater {
            // Kontra, Qt and KDE Frameworks first; the libraries on request (about 70 lines
            // pushed the shortcuts out of reach, QA 13.10.).
            model: allLicences.checked ? about.licences : about.licences.slice(0, about.mainLicences)
            delegate: RowLayout {
                required property var modelData
                Layout.columnSpan: 2
                spacing: KanteStyle.unit(16)
                QQC2.Label {
                    Layout.preferredWidth: KanteStyle.unit(220)
                    elide: Text.ElideRight
                    text: modelData.name + (modelData.version !== "" ? " " + modelData.version : "")
                    font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, false)
                    color: KanteStyle.strongTextColor
                }
                QQC2.Label {
                    Layout.fillWidth: true
                    wrapMode: Text.WordWrap
                    text: modelData.license
                    color: KanteStyle.textColor
                }
            }
        }
    }
    KanteButton {
        id: allLicences
        checkable: true
        emphasis: KanteButton.Emphasis.Quiet
        text: texts.t("about.all", { n: about.licences.length - about.mainLicences })
    }
}
