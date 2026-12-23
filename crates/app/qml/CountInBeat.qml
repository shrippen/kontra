import QtQuick
import QtQuick.Controls as QQC2
import Kante

// The count-in over the notes: the beat being counted, large enough to read with the bass in
// hand. Before, the page stood still for a bar and looked as if it hung.
QQC2.Label {
    id: beat

    readonly property var ctl: applicationWindow().ctl
    // Low windows leave little room for the notes; the number stays inside it.
    readonly property int size: Math.max(KanteStyle.unit(24), Math.min(KanteStyle.unit(120), parent.height * 0.5))

    anchors.centerIn: parent
    visible: ctl.countInBeat > 0
    text: ctl.countInBeat
    color: KanteStyle.accentColor
    // Pixels to points at 96 dpi, as KanteStyle.fontPixels counts.
    font: KanteStyle.headingFont(size * 3 / 4)
    // On the page's ground, not on the staff lines.
    padding: KanteStyle.unit(12)
    background: Rectangle {
        color: KanteStyle.backgroundColor
        opacity: 0.85
        radius: KanteStyle.unit(8)
    }
    // The clicks are what a screen reader's user hears; a spoken number would cover them.
    Accessible.ignored: true
}
