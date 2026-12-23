import QtQuick
import QtTest
import Kante
import ".."

// The start page's week (LH-ALL-06). Run by scripts/check-video.sh.
Item {
    id: root
    width: 800
    height: 300

    readonly property QtObject texts: QtObject {
        function t(key, args) { return args && args.minutes !== undefined ? key + " " + args.minutes : key }
    }
    Component { id: part; WeekBars { texts: root.texts; width: 800 } }

    TestCase {
        name: "WeekBars"
        when: windowShown

        function test_todayInWords_data() {
            return [{ tag: "nothing", minutes: [5, 0], text: "home.today.none" },
                    { tag: "short", minutes: [5, 0.4], text: "home.today.under" },
                    { tag: "some", minutes: [0, 12.4], text: "home.today.some 12" }]
        }
        function test_todayInWords(row) {
            const week = createTemporaryObject(part, root, { minutes: row.minutes })
            compare(findChild(week, "today").text, row.text)
        }
    }
}
