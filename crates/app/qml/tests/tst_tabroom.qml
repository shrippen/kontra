import QtQuick
import QtTest
import Kante
import ".."

// The signs at the notes stand free of the next note's (review #453): fret numbers with the
// written finger and ghost brackets, and the notation's "not heard" box. Run by scripts/check-video.sh.
Item {
    id: root
    width: 1920
    height: 1080

    readonly property int staffSettleMs: 0
    property bool presenting: false

    // Eight bars of eighths on one string at 120 BPM: frets 10 12 10 13, fingers 1 3 1 4; in
    // the ghost piece every second note is a ghost.
    function eighths(ghosts) {
        const notes = []
        for (let i = 0; i < 64; i++) {
            notes.push({ time: i * 0.25, duration: 0.25, beats: 0.5, midi: 40, string: 1,
                         fret: [10, 12, 10, 13][i % 4], finger: ["1", "3", "1", "4"][i % 4],
                         technique: ghosts && i % 2 === 0 ? "ghost" : "" })
        }
        return notes
    }
    property var piece: eighths(false)
    property string view: "tab"

    readonly property QtObject texts: QtObject {
        function t(key) { return key }
    }
    readonly property QtObject ctl: QtObject {
        property string mode: "song"
        property string view: root.view
        property bool playing: false
        property bool call: false
        property real position: 0
        property real duration: 16
        property real speed: 1
        property string barsJson: JSON.stringify([0, 1, 2, 3, 4, 5, 6, 7].map(function(b) {
            return { time: b * 2, numerator: 4, denominator: 4 }
        }))
        property string notesJson: JSON.stringify(root.piece)
        property string staffJson: JSON.stringify({ notes: root.piece, rests: [], keyFifths: 0, chords: [] })
        property string stringNamesJson: JSON.stringify(["E", "A", "D", "G"])
        function choicesJson() {
            return JSON.stringify({ mode: ["song"], view: [root.view], pocket: ["free"] })
        }
    }
    function applicationWindow() { return root }

    Component {
        id: pageComponent
        PracticePage {}
    }

    TestCase {
        name: "TabRoom"
        when: windowShown

        // Fret numbers and fingers shown under `item`, as rectangles in `view`.
        function marks(item, view, found) {
            if (item.visible && typeof item.text === "string" && /^(\(?\d+\)?|x)$/.test(item.text)
                    && item.font.pixelSize >= Math.round(view.ls * 0.6)) {
                const at = item.mapToItem(view, (item.width - item.contentWidth) / 2, 0)
                found.push({ x: at.x, y: at.y, w: item.contentWidth, h: item.height, text: item.text })
            }
            for (let i = 0; i < item.children.length; i++) {
                marks(item.children[i], view, found)
            }
            return found
        }

        // The worst overlap in pixels between two of them.
        function covered(view) {
            const all = marks(view, view, []).filter(function(m) { return m.y > view.staffTop - view.ls })
            let worst = 0
            for (let i = 0; i < all.length; i++) {
                for (let j = i + 1; j < all.length; j++) {
                    const a = all[i], b = all[j]
                    const w = Math.min(a.x + a.w, b.x + b.w) - Math.max(a.x, b.x)
                    const h = Math.min(a.y + a.h, b.y + b.h) - Math.max(a.y, b.y)
                    if (w > 0 && h > 0) {
                        worst = Math.max(worst, w)
                    }
                }
            }
            return { worst: worst, count: all.length }
        }

        function test_numbersStandFree_data() {
            const rows = []
            for (const view of ["tab", "combined"]) {
                for (const size of [[1296, 792], [1920, 1080]]) {
                    for (const presenting of [false, true]) {
                        for (const ghosts of [false, true]) {
                            rows.push({ tag: view + " " + size[0] + (presenting ? " present" : "") + (ghosts ? " ghost" : ""),
                                        view: view, size: size, presenting: presenting, ghosts: ghosts })
                        }
                    }
                }
            }
            return rows
        }

        function test_numbersStandFree(row) {
            root.view = row.view
            root.presenting = row.presenting
            root.piece = root.eighths(row.ghosts)
            const page = createTemporaryObject(pageComponent, root,
                                               { width: row.size[0], height: row.size[1] })
            tryVerify(function() { return page.noteViews.length >= 1 })
            const tab = page.noteViews[page.noteViews.length - 1]
            waitForRendering(page)
            wait(50)
            const seen = covered(tab)
            verify(seen.count >= 16, "numbers and fingers found: " + seen.count)
            verify(seen.worst <= 0.5, seen.worst.toFixed(1) + " px covered at ls " + tab.ls.toFixed(1))
        }

        // Technique marks under `item`, as rectangles in `view`.
        function signs(item, view, found) {
            if (item.visible && item.signWidth !== undefined && item.drawn) {
                const from = item.mapToItem(view, 0, 0)
                const to = item.mapToItem(view, item.width, item.height)
                found.push({ x: from.x, y: from.y, w: to.x - from.x, h: to.y - from.y })
            }
            for (let i = 0; i < item.children.length; i++) {
                signs(item.children[i], view, found)
            }
            return found
        }

        // Eighths: h not heard, p played, an unheard ghost note, h played.
        function test_signsStandFree_data() {
            const rows = []
            for (const view of ["notation", "combined"]) {
                for (const size of [[1296, 792], [1920, 1080]]) {
                    for (const presenting of [false, true]) {
                        rows.push({ tag: view + " " + size[0] + (presenting ? " present" : ""),
                                    view: view, size: size, presenting: presenting })
                    }
                }
            }
            return rows
        }

        function test_signsStandFree(row) {
            const notes = root.eighths(false)
            notes.forEach(function(note, i) { note.technique = ["hammer", "pull", "ghost", "hammer"][i % 4] })
            root.view = row.view
            root.presenting = row.presenting
            root.piece = notes
            const page = createTemporaryObject(pageComponent, root, { width: row.size[0], height: row.size[1] })
            tryVerify(function() { return page.noteViews.length >= 1 })
            const staff = page.noteViews[row.view === "combined" ? page.noteViews.length - 2 : page.noteViews.length - 1]
            waitForRendering(page)
            for (let i = 0; i < notes.length; i++) {
                staff.setTechniqueResult(i, i % 2 === 0 ? "unheard" : "played")
            }
            wait(50)
            const all = signs(staff, staff, [])
            verify(all.length >= 4, "signs found: " + all.length)
            let worst = 0
            for (let i = 0; i < all.length; i++) {
                for (let j = i + 1; j < all.length; j++) {
                    const a = all[i], b = all[j]
                    const w = Math.min(a.x + a.w, b.x + b.w) - Math.max(a.x, b.x)
                    if (w > worst && Math.min(a.y + a.h, b.y + b.h) > Math.max(a.y, b.y)) {
                        worst = w
                    }
                }
            }
            verify(worst <= 0.5, worst.toFixed(1) + " px covered")
        }
    }
}
