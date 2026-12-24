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
            { title: "Try", blocks: [
                { kind: "text", html: root.longText.slice(0, 1500) },
                { kind: "try", notes: ["E"], positions: [{ string: 3, fret: 0, label: "E" }] },
                { kind: "text", html: "Now the thinnest string." },
                { kind: "try", notes: ["G"], positions: [{ string: 0, fret: 0, label: "G" }] }
            ] },
            { title: "End", blocks: [{ kind: "question", html: "?", options: ["a", "b"], answer: 0 }] }
        ],
        open: [{ page: 3, block: 0 }]
    })
    readonly property int tryPage: 2
    readonly property int lastPage: 3
    // An ear round as `Core::ear_json` tells it.
    function earRound(solved) {
        return JSON.stringify({ solved: solved, prompting: false, silent: false, listening: true,
                                played: [], reveal: "E", positions: [] })
    }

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
                property int prompts: 0
                function lessonSeen(id, step) {}
                function lessonEar(id, step, block) { earState = root.earRound(false); return true }
                function lessonAnswer(id, step, block, option) { return option === 0 }
                function earPlay() { prompts++ }
                function earStop() { earState = "" }
                function glossaryJson(id) {
                    return JSON.stringify({ title: "Term", lesson: null, blocks: [{ kind: "try", notes: ["E"] }] })
                }
                function termEar(id, block) { earState = root.earRound(false) }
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

        // Every fretboard on the page that is shown, from top to bottom.
        function fretboards(item) {
            const own = item.markers !== undefined && item.visible ? [item] : []
            return Array.from(item.children || []).reduce(function(all, child) {
                return all.concat(fretboards(child))
            }, own)
        }

        function pageAt(step) {
            const win = createTemporaryObject(windowComponent, root)
            const page = win.pageStack.currentItem
            tryVerify(function() { return page.footer.width > 0 })
            page.go(step)
            waitForRendering(win.contentItem)
            return page
        }

        // Every button with `text` on the page, from top to bottom.
        function buttons(item, text) {
            const own = item.text === text && item.clicked !== undefined ? [item] : []
            return Array.from(item.children || []).reduce(function(all, child) {
                return all.concat(buttons(child, text))
            }, own).filter(function(b) { return b.visible })
        }

        // QA Q1-08: "listen" was grey until the first try.
        function test_listenBeforeTheFirstTry() {
            const page = pageAt(root.tryPage)
            const listen = buttons(page.flickable.contentItem, "learn.listen")[0]
            verify(listen.enabled)
            listen.click()
            compare(page.ctl.prompts, 1)
            compare(page.earBlock, 1)
        }

        // QA Q1-14: the answer marked every place of the pitch, not the one the lesson asks for.
        function test_solvedMarksOnlyTheAskedPlace() {
            const page = pageAt(root.tryPage)
            buttons(page.flickable.contentItem, "learn.try")[1].click()
            const solved = JSON.parse(root.earRound(true))
            solved.positions = [0, 5, 10].map(function(fret, string) {
                return { string: string, fret: fret, role: "current" }
            })
            page.ctl.earState = JSON.stringify(solved)
            const boards = fretboards(page.flickable.contentItem)
            compare(boards.length, 2)
            compare(boards[1].markers.length, 1)
            compare(boards[1].markers[0].fret, 0)
            compare(boards[1].markers[0].role, "current")
            compare(boards[0].markers[0].role, "scale")
        }

        // QA Q1-20: the tick of the solved string went away with the next try.
        function test_solvedStaysWhileTheNextIsTried() {
            const page = pageAt(root.tryPage)
            const content = page.flickable.contentItem
            const tries = buttons(content, "learn.try")
            tries[0].click()
            page.ctl.earState = root.earRound(true)
            tries[1].click()
            let boards = fretboards(content)
            compare(boards[0].markers[0].role, "current")
            compare(boards[1].markers[0].role, "scale")
            // Back to the first: the second, never solved, has no tick.
            tries[0].click()
            boards = fretboards(content)
            compare(boards[1].markers[0].role, "scale")
            // "Listen" on a solved block that is not running starts its own question.
            tries[1].click()
            buttons(content, "learn.listen")[0].click()
            compare(page.earBlock, 1)
        }

        // Review #448: "listen" stayed grey on a task solved while its prompt still sounded.
        function test_listenOnASolvedTaskIsNotGrey() {
            const page = pageAt(root.tryPage)
            const content = page.flickable.contentItem
            const tries = buttons(content, "learn.try")
            tries[0].click()
            const solved = JSON.parse(root.earRound(true))
            solved.prompting = true
            page.ctl.earState = JSON.stringify(solved)
            tries[1].click()
            verify(buttons(content, "learn.listen")[0].enabled)
        }

        // Review #448: a round solved in the glossary layer ticked off the lesson's task below.
        function test_glossaryRoundDoesNotSolveTheTask() {
            const win = createTemporaryObject(windowComponent, root)
            const page = win.pageStack.currentItem
            tryVerify(function() { return page.footer.width > 0 })
            page.go(root.tryPage)
            waitForRendering(win.contentItem)
            const content = page.flickable.contentItem
            buttons(content, "learn.try")[0].click()
            const layer = win.pageStack.layers.push(Qt.resolvedUrl("../GlossaryPage.qml"), { termId: "t" })
            tryVerify(function() { return buttons(layer.flickable.contentItem, "learn.try").length === 1 })
            buttons(layer.flickable.contentItem, "learn.try")[0].click()
            page.ctl.earState = root.earRound(true)
            win.pageStack.layers.pop()
            page.ctl.earStop()
            tryVerify(function() { return fretboards(content).length === 2 })
            compare(fretboards(content)[0].markers[0].role, "scale")
        }

        // Review #448: a round solved in the upper of two glossary entries counted for the
        // lower one.
        function test_upperEntryRoundDoesNotCountBelow() {
            const win = createTemporaryObject(windowComponent, root)
            tryVerify(function() { return win.pageStack.currentItem !== null })
            const open = function() {
                const layer = win.pageStack.layers.push(Qt.resolvedUrl("../GlossaryPage.qml"), { termId: "t" })
                tryVerify(function() { return buttons(layer.flickable.contentItem, "learn.try").length === 1 })
                buttons(layer.flickable.contentItem, "learn.try")[0].click()
                return layer
            }
            const lower = open()
            compare(lower.earBlock, 0)
            const upper = open()
            compare(upper.earBlock, 0)
            compare(lower.earBlock, -1)
        }

        // QA Q1-07: "done" pushed the second task over the edge.
        function test_nextTaskComesIntoView() {
            const page = pageAt(root.tryPage)
            const tries = buttons(page.flickable.contentItem, "learn.try")
            compare(tries.length, 2)
            tries[0].click()
            page.ctl.earState = root.earRound(true)
            tryVerify(function() {
                const bottom = tries[1].mapToItem(page.flickable, 0, tries[1].height).y
                return bottom <= page.flickable.height
            }, 1000, "the second task is on the screen")
        }

        // QA Q1-07: Page Down left the step before its end was seen.
        function test_pageDownScrollsFirst() {
            const page = pageAt(root.tryPage)
            verify(!page.flickable.atYEnd, "the step is longer than the window")
            page.pageDown()
            compare(page.step, root.tryPage)
            verify(page.flickable.contentY > 0)
            for (let i = 0; i < 5 && page.step === root.tryPage; i++) {
                page.pageDown()
            }
            compare(page.step, root.tryPage + 1)
        }

        // QA Q1-03: leaving with the question open looked like finishing.
        function test_openQuestionIsSaid() {
            const page = pageAt(root.lastPage)
            compare(buttons(page.footer, "learn.finish").length, 0)
            compare(buttons(page.footer, "learn.finish.open").length, 1)
            buttons(page.flickable.contentItem, "a")[0].click()
            compare(buttons(page.footer, "learn.finish").length, 1)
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
