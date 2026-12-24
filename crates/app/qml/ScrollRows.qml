import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import Kante

// Rows in a column that scroll where their layout gives them less than their height; the
// keyboard focus stays in view. The bar's room is kept at any height: the rows' width, and so
// their height, must not depend on whether they scroll (the page decides its layout by it).
Flickable {
    id: rows

    default property alias content: column.data
    property alias spacing: column.spacing
    readonly property bool scrolls: contentHeight > height + 1

    implicitHeight: column.implicitHeight
    contentWidth: width
    contentHeight: column.implicitHeight
    clip: scrolls
    interactive: scrolls
    boundsBehavior: Flickable.StopAtBounds
    QQC2.ScrollBar.vertical: QQC2.ScrollBar { id: bar; policy: rows.scrolls ? QQC2.ScrollBar.AlwaysOn : QQC2.ScrollBar.AlwaysOff }

    readonly property KanteFocusFollow focusFollow: KanteFocusFollow { flickable: rows }

    ColumnLayout {
        id: column
        width: rows.width - bar.width - KanteStyle.unit(4)
    }
}
