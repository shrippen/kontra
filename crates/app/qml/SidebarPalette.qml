import QtQuick
import Kante

// The sidebar's entries in Kante's colours with Qt's own controls ("Fusion": Windows, a Linux
// without KDE). Those paint from Qt's palette, which follows the system, while Kirigami's labels
// follow Kante: on a light system pale text stood on white (review #401). The desktop's style
// takes only the highlight from it (QA 27.10.: green). Kante off: the system's.
QtObject {
    id: root

    required property QtObject drawer

    // In all three groups: the lines between the entries are disabled, a window in the back is inactive.
    readonly property var groups: [drawer.palette.active, drawer.palette.inactive, drawer.palette.disabled]
    readonly property var roles: ({
        base: KanteStyle.dialogColor,
        text: KanteStyle.textColor,
        button: KanteStyle.dialogColor,
        buttonText: KanteStyle.textColor,
        highlight: KanteStyle.accentColor,
        highlightedText: KanteStyle.accentForegroundColor
    })

    readonly property Instantiator bindings: Instantiator {
        model: root.groups.length * Object.keys(root.roles).length
        delegate: Binding {
            required property int index
            readonly property string role: Object.keys(root.roles)[index % Object.keys(root.roles).length]
            target: root.groups[Math.floor(index / Object.keys(root.roles).length)]
            property: role
            value: root.roles[role]
            when: KanteStyle.themed
        }
    }
}
