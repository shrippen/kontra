import QtQuick
import QtTest
import Kante
import ".."

// The progress page before the first run (QA Q1-09): a finished lesson stands there. Run by
// scripts/check-video.sh.
Item {
    id: root
    width: 1000
    height: 700

    // The language Kontra shows; none chosen, as `ctl.language` says.
    property string shown: "de"
    property var progress: ({ pieces: [], runs: [], lessons: [] })
    readonly property QtObject texts: QtObject {
        function t(key, args) { return key === "app.locale" ? root.shown : key + (args && args.title ? " " + args.title : "") }
    }
    readonly property QtObject ctl: QtObject {
        property bool qaRun: true
        property string language: ""
        function progressJson() { return JSON.stringify(root.progress) }
    }
    function applicationWindow() { return root }
    function readingPad(width) { return 0 }

    Component { id: pageComponent; ProgressPage { width: root.width; height: root.height } }

    TestCase {
        name: "ProgressPage"
        when: windowShown

        function texts(item) {
            return Array.from(item.children).reduce(function(all, child) { return all.concat(texts(child)) },
                                                    item.visible && item.text ? [String(item.text)] : [])
        }

        function charts(item, found) {
            if (item.axisTitle !== undefined || item.series !== undefined) {
                found.push(item)
            }
            for (let i = 0; i < item.children.length; i++) {
                charts(item.children[i], found)
            }
            return found
        }

        // Review #453: the decimal sign follows Kontra's language, not the system's.
        function test_chartsWriteKontrasDecimals() {
            const history = [{ unix: 0, speed: 0.5, hitRate: 0.5 }, { unix: 86400, speed: 1, hitRate: 1 }]
            root.progress = { pieces: [{ songId: "a", title: "A", artist: "", best: null, bestSpeed: null, practiceMin: 3,
                                         runs: 2, sections: [{ label: "V", best: 1, speed: 1, unix: 0, history: history }] }],
                              runs: [], lessons: [] }
            const page = createTemporaryObject(pageComponent, root)
            for (const row of [["de", ","], ["en", "."]]) {
                root.shown = row[0]
                const all = charts(page.flickable.contentItem, [])
                compare(all.length, 2)
                for (const chart of all) {
                    compare(chart.locale.decimalPoint, row[1], row[0])
                }
            }
            root.shown = "de"
        }

        function test_lessonsShowBeforeTheFirstRun() {
            root.progress = { pieces: [], runs: [],
                              lessons: [{ course: "", number: 1, title: "Start", done: 2, total: 5, lessons: ["Parts", "Tuning"] },
                                        { course: "Weber", number: 1, title: "Groove", done: 1, total: 3, lessons: ["Pulse"] }] }
            const page = createTemporaryObject(pageComponent, root)
            const shown = texts(page.flickable.contentItem)
            verify(shown.indexOf("learn.chapter Start") >= 0, shown)
            verify(shown.indexOf("Parts, Tuning") >= 0, shown)
            verify(shown.indexOf("Weber · learn.chapter Groove") >= 0, shown)
        }

        function test_noLessonNoHeading() {
            root.progress = { pieces: [], runs: [], lessons: [] }
            const page = createTemporaryObject(pageComponent, root)
            verify(!findChild(page, "lessonsLearned").visible)
        }
    }
}
