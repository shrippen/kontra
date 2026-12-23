import QtQuick
import QtTest
import Kante
import ".."

// The daily practice (LH-LRN-22): the card on the start page starts a round, each step opens
// its own way, the line under the page moves on and ends it. Run by scripts/check-video.sh.
Item {
    id: root
    width: 900
    height: 400

    property var opened: []
    readonly property var steps: [
        { kind: "quiz", title: "Quiz", minutes: 2 },
        { kind: "passage", path: "/a.gp", bar: 3, due: true },
        { kind: "passage", path: "/b.gp", bar: 5, due: false },
        { kind: "piece", path: "/c.gp" },
        { kind: "lesson", id: "septime" }
    ]

    QtObject {
        id: fakeCtl
        property int at: 0
        function pause() { root.opened.push("pause") }
        function daily(action) {
            at = action === "start" ? 1 : action === "next" && at > 0 ? at + 1 : 0
            if (at === 0 || at > root.steps.length) {
                at = 0
                return ""
            }
            return JSON.stringify({ at: at, count: root.steps.length, step: root.steps[at - 1] })
        }
    }
    QtObject {
        id: fakeOpener
        function repeat(item) { root.opened.push("repeat " + item.path + " " + item.bar) }
        function practise(path, bar) { root.opened.push("practise " + path + " " + bar) }
        function openPiece(path) { root.opened.push("open " + path) }
    }
    QtObject {
        id: fakeTexts
        function t(key, args) { return key + (args ? " " + JSON.stringify(args) : "") }
    }

    Component {
        id: roundComponent
        DailyRound {
            ctl: fakeCtl
            opener: fakeOpener
            onShowRequested: name => root.opened.push("show " + name)
            onLessonRequested: id => root.opened.push("lesson " + id)
        }
    }
    Component {
        id: barComponent
        DailyBar { width: root.width; texts: fakeTexts }
    }
    Component {
        id: cardComponent
        DailyCard { width: root.width; texts: fakeTexts }
    }

    TestCase {
        name: "Daily"
        when: windowShown

        function init() {
            root.opened = []
            fakeCtl.at = 0
        }

        function test_eachStepOpensItsWay() {
            var round = createTemporaryObject(roundComponent, root)
            compare(round.running, false)
            round.start()
            for (var i = 1; i < root.steps.length; i++) {
                round.next()
            }
            // Each step ends what still plays: a loop went on under the lesson (review #399).
            compare(root.opened, ["pause", "show quiz", "pause", "repeat /a.gp 3", "pause", "practise /b.gp 5",
                                  "pause", "open /c.gp", "pause", "lesson septime"])
            compare(round.last, true)
            round.next()
            compare(round.running, false)
        }

        function test_lineMovesOnAndEnds() {
            var round = createTemporaryObject(roundComponent, root)
            var bar = createTemporaryObject(barComponent, root, { daily: round })
            compare(bar.visible, false)
            round.start()
            compare(bar.visible, true)
            var next = findChild(bar, "dailyNext")
            var stop = findChild(bar, "dailyStop")
            compare(next.Accessible.name, "daily.next")
            var label = findChild(bar, "dailyLine")
            compare(label.text, 'daily.line {"at":1,"count":5,"title":"Quiz","minutes":2}')
            mouseClick(next)
            compare(round.round.at, 2)
            for (var i = 2; i < root.steps.length; i++) {
                round.next()
            }
            // Nothing after the last step: only the end.
            compare(next.visible, false)
            var shown = root.opened.length
            mouseClick(stop)
            compare(bar.visible, false)
            compare(root.opened.length, shown)
        }

        function test_cardListsTheStepsAndStarts() {
            var card = createTemporaryObject(cardComponent, root, { plan: null })
            compare(card.visible, false)
            card.plan = { summary: "Quiz · Lektion: Septime" }
            compare(card.visible, true)
            compare(card.titleText, "Quiz · Lektion: Septime")
            var started = 0
            card.started.connect(function() { started++ })
            var button = findChild(card, "dailyStart")
            compare(button.Accessible.name, "daily.start")
            mouseClick(button)
            compare(started, 1)
        }
    }
}
