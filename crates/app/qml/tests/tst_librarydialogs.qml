import QtQuick
import QtQuick.Controls as QQC2
import QtTest
import Kante
import ".."

// The two dialogs behind "Add pieces" (LH-BIB-17): the generator takes style, level, key, length
// and a variant to the bridge; a folder is linked, imported or imported as a setlist. Run by
// scripts/check-video.sh.
Item {
    id: root
    width: 900
    height: 700

    readonly property QtObject texts: QtObject {
        function t(key, args) { return key }
    }
    // The choice the core remembers, as `choicesJson` hands it out.
    readonly property var plainPiece: ({ style: "pop", level: "medium", key: 4, length: "normal" })
    property var piece: plainPiece
    readonly property QtObject ctl: QtObject {
        property var calls: []
        function choicesJson() { return JSON.stringify({ piece: root.piece }) }
        function generatePiece(style, level, key, bpm, seed, length) {
            calls.push(["piece", style, level, key, seed, length])
            return true
        }
        function linkFolder(url) { calls.push(["link", url]) }
        function importFolder(url, asSetlist) { calls.push(["import", url, asSetlist]) }
    }

    GenerateDialog { id: generate; ctl: root.ctl; texts: root.texts }
    AddFolderDialog { id: folder; ctl: root.ctl; texts: root.texts }
    SignalSpy { id: made; target: generate; signalName: "generated" }

    TestCase {
        name: "LibraryDialogs"
        when: windowShown

        function init() {
            root.ctl.calls = []
            root.piece = root.plainPiece
            made.clear()
        }

        function test_generateTakesTheChoicesAndAVariant() {
            generate.open()
            tryCompare(generate, "visible", true)
            generate.style = 3
            generate.level = 2
            generate.key = 9
            generate.length = 2
            generate.variant += 1
            generate.variant += 1
            generate.accept()
            compare(root.ctl.calls.length, 1)
            compare(root.ctl.calls[0], ["piece", "funk", "hard", 9, 2, "long"])
            compare(made.count, 1)
        }

        // QA 13.11.: the reset button appeared where "Another variant" was, so a second click on
        // the same spot went back to the plain piece.
        function test_anotherVariantStaysUnderThePointer() {
            generate.variant = 0
            generate.open()
            tryCompare(generate, "opened", true)
            var other = findChild(generate, "otherVariant")
            verify(other !== null)
            var spot = other.mapToItem(root, other.width / 2, other.height / 2)
            mouseClick(root, spot.x, spot.y)
            // The layout settles between two clicks of a hand.
            wait(100)
            mouseClick(root, spot.x, spot.y)
            compare(generate.variant, 2)
            generate.close()
        }

        // The same in a narrow window, where the row puts its controls on the left (review #325).
        function test_anotherVariantStaysUnderThePointerWhenNarrow() {
            root.width = 330
            generate.variant = 0
            generate.open()
            tryCompare(generate, "opened", true)
            wait(50)
            var other = findChild(generate, "otherVariant")
            var spot = other.mapToItem(root, other.width / 2, other.height / 2)
            mouseClick(root, spot.x, spot.y)
            wait(100)
            mouseClick(root, spot.x, spot.y)
            compare(generate.variant, 2)
            generate.close()
            root.width = 900
        }

        function test_aFirstPieceIsThePlainOne() {
            generate.open()
            generate.style = 0
            generate.accept()
            compare(root.ctl.calls[0], ["piece", "ballad", "medium", 4, 0, "normal"])
        }

        // QA M13: the dialog started with the same choices every time.
        function test_dialogShowsTheRememberedChoice() {
            root.piece = { style: "funk", level: "hard", key: 9, length: "long" }
            generate.variant = 3
            generate.open()
            compare([generate.style, generate.level, generate.key, generate.length, generate.variant],
                    [3, 2, 9, 2, 0])
            generate.close()
        }

        // Review #402: clicked, the segments kept showing the dropped choice after a reopening.
        function test_reopenedDialogShowsWhatItMakes() {
            generate.open()
            tryCompare(generate, "opened", true)
            var level = findChild(generate, "levelChoice")
            var length = findChild(generate, "lengthChoice")
            level.select(2)
            length.select(2)
            compare([generate.level, generate.length], [2, 2])
            generate.reject()
            tryCompare(generate, "visible", false)
            generate.open()
            compare([level.currentIndex, length.currentIndex], [1, 1])
            compare([generate.level, generate.length], [1, 1])
            // Clicked again it still follows.
            level.select(0)
            generate.level = 2
            generate.close()
            generate.open()
            compare(level.currentIndex, 1)
            generate.close()
        }

        function test_cancelRemembersNothing() {
            generate.open()
            generate.style = 3
            generate.key = 9
            generate.reject()
            tryCompare(generate, "visible", false)
            compare(root.ctl.calls, [])
            generate.open()
            compare([generate.style, generate.key], [1, 4])
            generate.close()
        }

        function test_folderIsLinkedByDefault() {
            folder.ask("file:///home/x/Bass%20Noten")
            tryCompare(folder, "visible", true)
            compare(folder.folderName, "Bass Noten")
            folder.accept()
            compare(root.ctl.calls, [["link", "file:///home/x/Bass%20Noten"]])
        }

        function test_folderCanBeImportedOrMadeASetlist() {
            folder.ask("file:///home/x/Gig")
            folder.way = 1
            folder.accept()
            folder.ask("file:///home/x/Gig")
            folder.way = 2
            folder.accept()
            compare(root.ctl.calls, [["import", "file:///home/x/Gig", false], ["import", "file:///home/x/Gig", true]])
        }

        function test_askStartsWithLinkAgain() {
            folder.way = 2
            folder.ask("file:///home/x/Gig")
            compare(folder.way, 0)
            folder.close()
        }
    }
}
