import QtQuick
import QtTest
import Kante
import ".."

// The picture of the bass in the first lesson. Run by scripts/check-video.sh.
Item {
    id: root
    width: 760
    height: 400

    readonly property var words: ({
        "parts.head": "Headstock", "parts.tuners": "Mechaniken", "parts.nut": "Sattel", "parts.frets": "Bünde",
        "parts.neck": "Hals", "parts.body": "Korpus", "parts.pickups": "Tonabnehmer", "parts.bridge": "Bridge",
        "parts.jack": "Buchse"
    })
    readonly property QtObject texts: QtObject {
        function t(key, args) { return root.words[key] || key }
    }
    Component { id: part; BassParts { texts: root.texts } }

    TestCase {
        name: "BassParts"
        when: windowShown

        function names(item) {
            return Object.values(root.words).map(function(w) { return find(item, w) }).filter(function(l) { return l !== null })
        }
        function find(item, text) {
            if (item.text === text) {
                return item
            }
            for (const child of item.children) {
                const found = find(child, text)
                if (found) {
                    return found
                }
            }
            return null
        }

        function test_namesStayApart_data() {
            return [{ tag: "lesson", width: 760 }, { tag: "narrow", width: 480 },
                    // As tight as 480 px in a wide font (CI: Headstock over Sattel).
                    { tag: "wide font", width: 380 }]
        }
        function test_namesStayApart(row) {
            const figure = createTemporaryObject(part, root, { width: row.width })
            figure.height = figure.implicitHeight
            waitForRendering(figure)
            const labels = names(figure)
            compare(labels.length, 9)
            for (const a of labels) {
                verify(a.x >= 0 && a.x + a.width <= figure.width, a.text + " inside")
                for (const b of labels) {
                    const apart = a === b || a.y !== b.y || a.x + a.width < b.x || b.x + b.width < a.x
                    verify(apart, a.text + " over " + b.text)
                }
            }
        }

        // A fretless bass has no frets to name.
        function test_fretlessHasNoFrets() {
            const figure = createTemporaryObject(part, root, { width: 760, fretless: true })
            compare(find(figure, "Bünde"), null)
            verify(find(figure, "Hals") !== null)
        }
    }
}
