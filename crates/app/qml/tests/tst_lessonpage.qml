import QtQuick
import QtTest
import org.kde.kirigami as Kirigami
import Kante
import ".."

// The lesson page (LH-LRN-07): its steps. Run by scripts/check-video.sh.
Item {
    id: root
    width: 1000
    height: 700

    readonly property string longText: new Array(400).fill("word").join(" ")
    readonly property var lesson: ({
        title: "Lesson", fits: true,
        pages: [
            { title: "Short", blocks: [{ kind: "text", html: "One line." }] },
            { title: "Long", blocks: [{ kind: "text", html: root.longText }, { kind: "parts" }] },
            { title: "End", blocks: [] }
        ]
    })

    Component {
        id: windowComponent
        Kirigami.ApplicationWindow {
            width: root.width
            height: root.height
            visible: true
            property string lessonId: "l"
            property int lessonPage: 0
            readonly property QtObject texts: QtObject {
                function t(key, args) { return key }
            }
            readonly property QtObject ctl: QtObject {
                property string courseFolderJson: ""
                property string earState: ""
                property string tuningJson: JSON.stringify(["E", "A", "D", "G"].map(function(n) { return { name: n } }))
                property string keyRangeJson: JSON.stringify({ low: 28, high: 60, names: [] })
                property bool lowStringOnTop: false
                property bool fretless: false
                property bool qaRun: true
                function lessonJson(id) { return JSON.stringify(root.lesson) }
                function lessonSeen(id, step) {}
            }
            function readingPad(width) { return 16 }
            function show(name) {}
            pageStack.initialPage: LessonPage {}
        }
    }

    TestCase {
        name: "LessonPage"
        when: windowShown

        function button(item, text) {
            if (item.text === text && item.clicked !== undefined) {
                return item
            }
            for (const child of item.children || []) {
                const found = button(child, text)
                if (found) {
                    return found
                }
            }
            return null
        }

        // Owner 22.12.: "Next" stood under the text, at another height on every step.
        function test_nextKeepsItsPlace() {
            const win = createTemporaryObject(windowComponent, root)
            const page = win.pageStack.currentItem
            const steps = findChild(page.footer, "lessonSteps")
            tryVerify(function() { return steps.height > 0 && page.footer.width > 0 })
            waitForRendering(win.contentItem)
            const next = button(steps, "learn.next")
            const at = next.mapToItem(null, 0, 0)

            page.go(1)
            waitForRendering(win.contentItem)
            compare(next.mapToItem(null, 0, 0), at)
            verify(at.y + next.height <= win.height, "on the screen")
        }
    }
}
