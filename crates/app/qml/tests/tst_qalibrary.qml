import QtQuick
import QtCore
import QtTest
import org.kde.kirigami as Kirigami
import Kante
import ".."

// QA round 2 (planung/qa/RUNDE-2.md), library findings. Run by scripts/check-video.sh.
Item {
    id: root
    width: 1100
    height: 700

    function piece(path, title, extra) {
        return Object.assign({ id: path, path: path, title: title, artist: "", format: "MID", origin: "folder",
                               bpm: null, lastPlayed: null, bestPercent: null, missing: false, tags: [], group: "" },
                             extra || {})
    }
    property var rows: [
        piece("/m/a.mid", "Alpha"),
        piece("/m/b.mid", "Never opened"),
        piece("/m/c.gp5", "Broken", { unreadable: true }),
        piece("/m/d.mid", "Gone", { missing: true })
    ]

    Component {
        id: windowComponent
        Kirigami.ApplicationWindow {
            width: root.width
            height: root.height
            visible: true
            readonly property QtObject texts: QtObject {
                function t(key, args) { return key + (args && args.name ? " " + args.name : "") }
            }
            readonly property QtObject ctl: QtObject {
                property string recentJson: JSON.stringify([{ path: "/m/sets/a.mid", title: "Alpha", lastUnix: 5 }])
                property string setlistsJson: JSON.stringify([{ name: "Gig", pieces: [{ path: "/m/a.mid", title: "Alpha", artist: "", missing: false }] }])
                property int libraryRevision: 0
                property string trackChoicesJson: "[]"
                property bool qaRun: true
                property bool loaded: false
                property string tagsJson: "[]"
                property string songSearchJson: ""
                property string llmProvider: "custom"
                property string llmModel: "fake"
                property bool llmBusy: false
                property bool llmKeyBusy: false
                property string errorText: ""
                property var added: []
                signal llmKeyState(string provider, string state, bool ready, string text)
                signal llmPieceOpened()
                function llmProvidersJson() { return "[]" }
                function llmCheckKey(provider) {}
                function choicesJson() {
                    return JSON.stringify({ piece: { style: "pop", level: "medium", key: 4, length: "normal" } })
                }
                function openFilter() { return "*.mid" }
                function folderUrl(path) { return /\/(exercises|packages)\/|^\/data\/pieces\//.test(path) ? "" : "file://" + path.substring(0, path.lastIndexOf("/")) }
                function libraryJson(source, sort, group, query) {
                    return JSON.stringify({ rows: root.rows, groups: [],
                                            counts: { own: 4, all: 4, recent: 0, origins: {}, folders: [], setlists: [] } })
                }
                function libraryRescan() {}
                function downloadsJson() { return "[]" }
                function setlistAdd(name, path) { added.push([name, path]) }
                function tagsJson() { return "[]" }
            }
            function readingPad(width) { return 0 }
            function show(page, section) {}
            pageStack.initialPage: LibraryPage {}
        }
    }

    TestCase {
        name: "QaLibrary"
        when: windowShown

        function open() {
            var win = createTemporaryObject(windowComponent, root)
            tryVerify(function() { return win.pageStack.currentItem !== null })
            return win
        }

        // Q2-07: only pieces opened before were offered, also those already in the list.
        function test_setlistOffersEveryPieceNotYetInIt() {
            var page = open().pageStack.currentItem
            page.pick("setlist:Gig")
            var combo = findChild(page, "setlistPieces")
            verify(combo, "the choice")
            tryCompare(combo, "visible", true)
            compare(combo.model, ["Never opened"])
        }

        // Review #447: two pieces of one title looked alike in the choice.
        function test_setlistTellsEqualTitlesApart() {
            var rows = root.rows
            root.rows = rows.concat([root.piece("/n/other.gp", "Alpha")])
            var page = open().pageStack.currentItem
            page.pick("setlist:Gig")
            var combo = findChild(page, "setlistPieces")
            tryCompare(combo, "visible", true)
            compare(combo.model, ["Never opened", "Alpha · other.gp"])
            root.rows = rows
        }

        // Review #447: the same title and file name in two folders still looked alike.
        function test_setlistNamesTheFolderOfTwins() {
            var rows = root.rows
            root.rows = [root.piece("/n/one/a.mid", "Alpha"), root.piece("/n/two/a.mid", "Alpha")]
            var page = open().pageStack.currentItem
            page.pick("setlist:Gig")
            var combo = findChild(page, "setlistPieces")
            tryCompare(combo, "visible", true)
            compare(combo.model, ["Alpha · a.mid · one", "Alpha · a.mid · two"])
            root.rows = rows
        }

        // Q2-07: the menu of a piece had no way into a setlist.
        function test_theMenuAddsToASetlist() {
            var win = open()
            var table = findChild(win.pageStack.currentItem, "libraryTable")
            var menu = findChild(table, "moreMenu")
            menu.piece = root.rows[1]
            var item = findChild(menu.contentItem, "toSetlist")
            verify(item, "menu entry")
            compare(item.text, "library.row.tosetlist Gig")
            verify(item.enabled)
            item.triggered()
            compare(win.ctl.added, [["Gig", "/m/b.mid"]])

            menu.piece = root.rows[0]
            compare(item.text, "library.row.insetlist Gig")
            verify(!item.enabled)
            menu.piece = root.rows[2]
            verify(!item.enabled, "a damaged file")
        }

        // Q2-10: a damaged file looked like a song, also to a screen reader.
        function test_aDamagedFileSaysSo() {
            var win = open()
            var table = findChild(win.pageStack.currentItem, "libraryTable")
            var list = findChild(table, "rows")
            tryVerify(function() { return list.itemAtIndex(2) !== null })
            var row = findChild(list.itemAtIndex(2), "row")
            verify(row.subtitle.indexOf("library.row.unreadable") >= 0, row.subtitle)
            verify(row.Accessible.description.indexOf("library.row.unreadable") >= 0)
        }

        // Q2-16: "C# Walk" was cut at the "#" in the suggested name.
        function test_theSuggestedNameKeepsTheWholeTitle() {
            var page = open().pageStack.currentItem
            findChild(page, "libraryTable").shareRequested("/m/a.mid", "C# Walk 100%", false)
            var dialog = findChild(page, "packageDialog")
            var url = dialog.selectedFile.toString()
            compare(decodeURIComponent(url.split("/").pop()), "C# Walk 100%.kontra")
            dialog.close()
        }

        // Q2-18: the wish closed the generator, and the choices were gone.
        function test_theGeneratorComesBackAfterTheWish() {
            var page = open().pageStack.currentItem
            var generate = findChild(page, "generator")
            generate.open()
            tryCompare(generate, "opened", true)
            generate.style = 3
            generate.key = 9
            generate.variant = 2
            findChild(generate, "wishButton").clicked()

            tryVerify(function() { return findChild(generate, "pieceWish") !== null })
            var wish = findChild(generate, "pieceWish")
            tryCompare(wish, "opened", true)
            wish.reject()
            tryCompare(generate, "opened", true)
            compare([generate.style, generate.key, generate.variant], [3, 9, 2])
            generate.close()

            // Opened anew it starts from the last piece made again.
            tryCompare(generate, "visible", false)
            generate.open()
            compare([generate.style, generate.key, generate.variant], [1, 4, 0])
            generate.close()
        }

        // Q2-19: "Add folder" opened in the empty Music folder.
        function test_addFolderStartsWhereTheLastPieceLies() {
            var win = open()
            var dialog = findChild(win.pageStack.currentItem, "folderDialog")
            compare(dialog.currentFolder.toString(), "file:///m/sets")
            win.ctl.recentJson = "[]"
            compare(dialog.currentFolder.toString(),
                    StandardPaths.writableLocation(StandardPaths.MusicLocation).toString())
        }
    }
}
