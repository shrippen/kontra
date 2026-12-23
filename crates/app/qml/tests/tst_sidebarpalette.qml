import QtQuick
import QtTest
import QtQuick.Controls.Fusion as Fusion
import Kante
import ".."

// The sidebar on a light system with Qt's "Fusion" (Windows): its entries were white under
// Kante's pale text (review #401). Kante off: the system's colours again.
Item {
    id: root
    width: 300
    height: 200

    Fusion.Pane {
        id: pane
        palette.base: "white"
        palette.text: "black"
        palette.buttonText: "black"
        palette.disabled.base: "#efefef"
        Column {
            Fusion.ItemDelegate { id: entry; text: "Start" }
            Fusion.ItemDelegate { id: line; enabled: false }
            Fusion.ToolButton { id: close; text: "Close" }
        }
    }
    SidebarPalette { drawer: pane }

    TestCase {
        name: "SidebarPalette"
        when: windowShown

        property int kindBefore: KanteStyle.Kind.System
        function initTestCase() { kindBefore = KanteStyle.kind }
        function cleanupTestCase() { KanteStyle.kind = kindBefore }

        function test_entriesFollowKante() {
            KanteStyle.kind = KanteStyle.Kind.Kante
            compare(entry.background.color, KanteStyle.dialogColor)
            compare(entry.palette.text, KanteStyle.textColor)
            compare(line.background.color, KanteStyle.dialogColor)
            compare(close.palette.buttonText, KanteStyle.textColor)
        }

        function test_systemKeepsItsOwn() {
            KanteStyle.kind = KanteStyle.Kind.Kante
            KanteStyle.kind = KanteStyle.Kind.System
            compare(entry.background.color, "#ffffff")
            compare(line.background.color, "#efefef")
            compare(close.palette.buttonText, "#000000")
        }
    }
}
