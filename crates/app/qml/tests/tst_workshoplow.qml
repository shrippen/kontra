import QtQuick
import QtTest
import org.kde.kirigami as Kirigami
import Kante
import ".."

// The workshop counts a page as low from 820 px (QA 14.11., J-C12, P4): bars, target tempo,
// blocks and density leave the lane about 60 px at 792 px. Other modes keep 560.
// Run by scripts/check-video.sh.
Item {
    id: root
    width: 1296
    height: 792

    readonly property QtObject texts: QtObject {
        function t(key) { return key }
    }
    property QtObject ctl: QtObject {
        property string mode: "workshop"
        property string view: "combined"
        // No backing track: without these the fake's rows for it took room.
        property string backingName: ""
        property string stemsJson: ""
        property bool backingLoading: false
        property bool call: false
        property bool playing: false
        function choicesJson() {
            return JSON.stringify({
                mode: ["play", "song", "wait", "workshop"],
                view: ["lane", "tab", "notation", "combined", "keys"],
                pocket: ["free", "onbeat", "laidback", "pushed"]
            })
        }
    }
    function applicationWindow() { return root }

    Component {
        id: pageComponent
        PracticePage {
            width: 1296
            height: 792
        }
    }

    TestCase {
        name: "WorkshopLow"
        when: windowShown

        function pageIn(mode) {
            root.ctl.mode = mode
            var page = createTemporaryObject(pageComponent, root)
            verify(page, "page created")
            return page
        }

        function cleanup() { root.ctl.playing = false }

        function named(item, name) {
            if (item.Accessible.name === name || item.text === name) {
                return item
            }
            for (const child of item.children) {
                const found = named(child, name)
                if (found) {
                    return found
                }
            }
            return null
        }

        // J-D1, step 4: the singer wants it higher in the middle of the song (review #400: the
        // control was locked while playing). Folding stays possible, too.
        function test_transposeWhilePlaying() {
            const page = pageIn("song")
            root.ctl.playing = true
            const field = named(page, "transpose.title")
            verify(field !== null)
            verify(field.enabled, "transpose")
            verify(!named(page, "pocket.title").enabled, "the timing aim rests")
        }
        function test_foldWhilePlaying() {
            const page = pageIn("workshop")
            root.ctl.playing = true
            verify(named(page, "practice.unfold").enabled)
        }

        function test_workshopIsLowAt792() {
            var page = pageIn("workshop")
            verify(page.compact, "compact")
            verify(!page.fretboardRoom, "no fretboard")
            verify(page.lean, "settings folded")
        }

        function test_otherModesKeepTheFretboardAt792() {
            var page = pageIn("song")
            verify(!page.compact, "not compact")
            verify(page.fretboardRoom, "fretboard")
            verify(!page.lean, "settings shown")
        }
    }
}
