import QtQuick
import QtTest
import Kante
import ".."

// The start page's week (LH-ALL-06). Run by scripts/check-video.sh.
Item {
    id: root
    width: 800
    height: 300

    // The language Kontra shows.
    property string shown: "de"
    readonly property QtObject texts: QtObject {
        function t(key, args) { return key === "app.locale" ? root.shown : args && args.minutes !== undefined ? key + " " + args.minutes : key }
    }
    Component { id: part; WeekBars { texts: root.texts; width: 800 } }

    TestCase {
        name: "WeekBars"
        when: windowShown

        // Review #453: the decimal sign follows Kontra's language, not the system's.
        function test_chartWritesKontrasDecimals() {
            for (const row of [["de", ","], ["en", "."]]) {
                root.shown = row[0]
                const week = createTemporaryObject(part, root, { minutes: [7.5] })
                const chart = Array.from(week.children).find(function(child) { return child.axisTitle !== undefined })
                compare(chart.locale.decimalPoint, row[1], row[0])
            }
        }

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
