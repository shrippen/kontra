import QtQuick
import QtTest
import org.kde.kirigami as Kirigami
import Kante
import ".."

// The library page as a whole (LH-BIB-17): its head stays at the top, whatever the source
// holds. Run by scripts/check-video.sh.
Item {
    id: root
    width: 1100
    height: 700

    // A library with one piece; `empty` leaves the chosen source without rows.
    property bool empty: false
    // Pieces of the player's own.
    property int own: 0
    readonly property var counts: ({
        own: root.own, all: 1, recent: 0,
        origins: { exercise: 1, generated: 0, download: 0, imported: 0, folder: 0 },
        folders: [{ path: "/m/Gone", name: "Gone", count: 0, missing: true, cutOff: false,
                    children: [] }],
        setlists: []
    })
    readonly property var row: ({
        path: "/x/a.mid", title: "A", artist: "", origin: "exercise", originText: "Übung",
        kind: "MID", bpm: null, lastPlayed: null, lastText: "", result: null, resultText: "",
        missing: false, folder: "", tags: [], group: ""
    })

    Component {
        id: windowComponent
        Kirigami.ApplicationWindow {
            width: root.width
            height: root.height
            visible: true
            readonly property QtObject texts: QtObject {
                function t(key, args) { return key }
            }
            readonly property QtObject ctl: QtObject {
                property string recentJson: "[]"
                property string setlistsJson: "[]"
                property int libraryRevision: 0
                property int found: root.own
                property string trackChoicesJson: "[]"
                property bool qaRun: true
                property bool loaded: false
                property string tagsJson: "[]"
                property string songSearchJson: ""
                function openFilter() { return "*.zzz *.yyy" }
                function libraryJson(source, sort, group, query) {
                    // As in the app, only the revision tells of what a folder scan found.
                    const rows = root.empty ? [] : source === "own" ? [root.row, root.row] : [root.row]
                    return JSON.stringify({ counts: Object.assign({}, root.counts, { own: found }), rows: rows,
                                           groups: [] })
                }
                property int rescans: 0
                function libraryRescan() { rescans += 1 }
            }
            function readingPad(width) { return 0 }
            function show(page) {}
            pageStack.initialPage: LibraryPage {}
        }
    }

    TestCase {
        name: "LibraryPage"
        when: windowShown

        function headingOf(page) {
            return findChild(page, "libraryHeading")
        }

        // Owner 22.12.: the player's pieces were lost among 150 exercises. Without any, all.
        function test_opensWithTheOwnPieces() {
            root.own = 3
            compare(createTemporaryObject(windowComponent, root).pageStack.currentItem.source, "own")
            root.own = 0
            compare(createTemporaryObject(windowComponent, root).pageStack.currentItem.source, "all")
        }

        // Review #401: a linked folder is read after the page shows; its pieces open the page, too,
        // unless the player has chosen meanwhile.
        function test_ownPiecesFoundLater() {
            root.empty = false
            const page = createTemporaryObject(windowComponent, root).pageStack.currentItem
            compare(page.source, "all")
            root.own = 2
            tryCompare(page, "source", "own")
            tryVerify(function() { return page.view.rows.length === 2 }, 1000, "the rows follow the source")
            root.own = 0

            const chosen = createTemporaryObject(windowComponent, root).pageStack.currentItem
            chosen.pick("all")
            root.own = 2
            wait(50)
            compare(chosen.source, "all")
            root.own = 0
        }

        // QA 13.11.: without the table nothing in the column took the height, and the layout
        // centred the head (title, search, buttons) in the middle of the page.
        function test_headStaysAtTheTopOfAnEmptySource() {
            root.empty = false
            var win = createTemporaryObject(windowComponent, root)
            var page = win.pageStack.currentItem
            tryVerify(function() { return headingOf(page) !== null && headingOf(page).height > 0 })
            var top = headingOf(page).mapToItem(page, 0, 0).y

            root.empty = true
            win.ctl.libraryRevision += 1
            wait(50)
            compare(headingOf(page).mapToItem(page, 0, 0).y, top)
        }

        // QA 13.11.: an unmounted folder said "no pieces in this source"; it names the folder
        // as not found and is looked for again when picked.
        function test_aMissingFolderIsSaidAndLookedForAgain() {
            root.empty = true
            var win = createTemporaryObject(windowComponent, root)
            var page = win.pageStack.currentItem
            tryVerify(function() { return findChild(page, "libraryEmpty") !== null })
            var before = win.ctl.rescans
            page.pick("folder:/m/Gone")
            compare(findChild(page, "libraryEmpty").title, "library.folder.gone.title")
            compare(win.ctl.rescans, before + 1)
        }

        // The open dialog lists what the importer reads (the core's list), not a list of its own.
        function test_openDialogTakesItsFilterFromTheCore() {
            var win = createTemporaryObject(windowComponent, root)
            var page = win.pageStack.currentItem
            var dialog = findChild(page, "openDialog")
            verify(dialog, "dialog")
            verify(dialog.nameFilters[0].indexOf("(*.zzz *.yyy)") >= 0, dialog.nameFilters[0])
        }
    }
}
