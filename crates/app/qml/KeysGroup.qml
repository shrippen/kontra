import QtQuick.Layouts
import Kante

// All keyboard shortcuts in one place (LH-NF-07); a group of the settings page.
KanteSettingGroup {
    title: applicationWindow().texts.t("keys.title")
    countText: ""

    KeysList {
        Layout.fillWidth: true
        texts: applicationWindow().texts
    }
}
