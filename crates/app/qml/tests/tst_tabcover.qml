import QtQuick
import QtTest
import ".."

// Call and response (LH-LRN-19): a call that failed twice shows its tab, the others stay
// hidden, and a mark still lands on its own note. Run by scripts/check-video.sh.
Item {
    TabCover {
        id: cover
        times: [0, 0.5, 2, 2.5, 4]
    }

    TestCase {
        name: "TabCover"

        function init() {
            cover.hidden = "[]"
            cover.all = false
        }

        function test_nothingHidden() {
            compare(cover.places, [0, 1, 2, 3, 4])
            compare(cover.uncovered(["a", "b", "c", "d", "e"]), ["a", "b", "c", "d", "e"])
        }

        function test_firstCallHidden() {
            // The span's end belongs to the next call.
            cover.hidden = "[[0, 2]]"
            compare(cover.places, [-1, -1, 0, 1, 2])
            compare(cover.uncovered(["a", "b", "c", "d", "e"]), ["c", "d", "e"])
        }

        function test_probeHidesAll() {
            cover.all = true
            compare(cover.uncovered(["a", "b", "c", "d", "e"]), [])
        }
    }
}
