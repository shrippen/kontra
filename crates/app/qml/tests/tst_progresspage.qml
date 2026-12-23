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

    property var progress: ({ pieces: [], runs: [], lessons: [] })
    readonly property QtObject texts: QtObject {
        function t(key, args) { return key + (args && args.title ? " " + args.title : "") }
    }
    readonly property QtObject ctl: QtObject {
        property bool qaRun: true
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
