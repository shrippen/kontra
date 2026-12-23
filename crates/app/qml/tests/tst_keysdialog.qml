import QtQuick
import QtTest
import org.kde.kirigami as Kirigami
import Kante
import ".."

// The shortcuts over a page (LH-NF-07). Run by scripts/check-video.sh.
Item {
    id: root
    width: 900
    height: 600

    readonly property QtObject texts: QtObject {
        function t(key, args) { return key }
    }
    Kirigami.ApplicationWindow {
        id: win
        width: 900
        height: 600
        visible: true
        KeysDialog { id: dialog; texts: root.texts }
    }

    TestCase {
        name: "KeysDialog"
        when: windowShown

        function test_opensInsideTheWindow() {
            dialog.open()
            tryCompare(dialog, "opened", true)
            verify(dialog.width > 0 && dialog.width <= win.width)
            verify(dialog.height <= win.height, "height " + dialog.height)
            dialog.close()
            tryCompare(dialog, "visible", false)
        }
    }
}
