import QtQuick
import QtTest
import Kante
import ".."

// Words a beginner needs explained (QA round 1, Q1-15): "?" at the goal and at the tuner's
// "ct", the song map's hint under the map. Run by scripts/check-video.sh.
Item {
    id: root
    width: 1100
    height: 800

    readonly property QtObject texts: QtObject {
        readonly property var map: ({})
        function t(key) { return key }
    }
    readonly property QtObject ctl: QtObject {
        property bool loaded: true
        property string title: "Groove"
        property string mode: "song"
        property string view: "lane"
        property string tuningJson: "[]"
        property string tunerNote: "E1"
        property real tunerCents: -12
        property real tunerMidi: 28
        property real peakDb: -12
        property real rmsDb: -18
        property bool clipped: false
        property bool tunerActive: false
        property bool playing: false
        function loadedGoal() { return "Ziel" }
        function loadedGoalTopic() { return "goal.timing" }
        function termJson(topic) { return JSON.stringify({ id: "x", title: topic, text: "text" }) }
        function startTuner() {}
        function stopTuner() {}
        function songMap() {
            return JSON.stringify({ values: [1, 0.5], labels: ["1", "2"], tips: [], loop: null, played: true })
        }
    }
    function applicationWindow() { return root }
    function readingPad(pageWidth) { return 0 }

    Component { id: practice; PracticePage { width: 1100; height: 800 } }
    Component { id: tuner; TunerPage { width: 1100; height: 800 } }
    Component { id: songMap; SongMap { width: 800 } }

    TestCase {
        name: "QaWords"
        when: windowShown

        // The first item below `item` for which `matches` holds.
        function find(item, matches) {
            if (matches(item)) {
                return item
            }
            for (let i = 0; i < item.children.length; i++) {
                const found = find(item.children[i], matches)
                if (found) {
                    return found
                }
            }
            return null
        }

        function tip(page, topic) {
            waitForRendering(page)
            return find(page, function(i) { return i.topic === topic })
        }

        function test_goalHasItsTerm() {
            const found = tip(createTemporaryObject(practice, root), "goal.timing")
            verify(found, "no \"?\" at the goal")
            verify(found.visible)
        }

        function test_tunerExplainsCents() {
            const found = tip(createTemporaryObject(tuner, root), "tuner.cents")
            verify(found, "no \"?\" at the tuner")
            verify(found.visible)
        }

        // Under the map in words; a screen reader hears it once, as the map's description.
        function test_songMapShowsItsHint() {
            const map = createTemporaryObject(songMap, root)
            waitForRendering(map)
            const hint = find(map, function(i) { return i.text === "songmap.hint" })
            verify(hint, "the hint is not on the screen")
            verify(hint.visible)
            verify(hint.Accessible.ignored)
            verify(find(map, function(i) { return i.Accessible.description === "songmap.hint" }))
        }
    }
}
