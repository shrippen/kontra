import QtQuick
import Kante

// Controls for between runs (timing aim, density, call and response): while playing
// they fade, so the notes stand alone; their place stays, so the notes do not move.
Row {
    readonly property bool resting: applicationWindow().ctl.playing

    spacing: KanteStyle.unit(8)
    height: KanteStyle.heightMedium
    opacity: resting ? 0 : 1
    enabled: !resting

    Behavior on opacity {
        enabled: KanteStyle.animate
        NumberAnimation { duration: KanteStyle.duration }
    }
}
