import QtQuick

// The daily practice under way (LH-LRN-22): the core holds the round, this opens each step the
// way its page does. Main.qml owns one.
QtObject {
    id: daily

    required property var ctl
    required property var opener
    signal showRequested(string name)
    signal lessonRequested(string id)

    // `{at, count, step: {kind, title, path, bar, id, due}}`, null without a round.
    property var round: null
    readonly property bool running: round !== null
    readonly property bool last: running && round.at >= round.count

    function start() { take(ctl.daily("start")) }
    function next() { take(ctl.daily("next")) }
    function stop() { take(ctl.daily("stop")) }

    function take(json) {
        round = json === "" ? null : JSON.parse(json)
        if (running) {
            // A loop never ends by itself; it played on under the next step.
            ctl.pause()
            open(round.step)
        }
    }

    function open(step) {
        if (step.kind === "quiz") {
            showRequested("quiz")
        } else if (step.kind === "lesson") {
            lessonRequested(step.id)
        } else if (step.kind !== "passage") {
            opener.openPiece(step.path)
        } else if (step.due) {
            opener.repeat(step)
        } else {
            opener.practise(step.path, step.bar)
        }
    }
}
