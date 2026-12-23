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
        // The setup's level step.
        property string inputDevicesJson: "[]"
        property string inputDevice: ""
        property bool laptopJack: false
        property string levelState: "good"
        property bool suggestLaptop: false
        property string inputState: "connected"
        property string inputDetail: "Interface"
        property bool calibrating: false
        property string calibrationText: ""
        property int calibrationBeat: -1
        property real latencyMs: 0
        property string instrument: "bass"
        property int strings: 4
        property bool fretless: false
        property string connection: "interface"
        property string midiPortName: ""
        property string midiPortsJson: "[]"
        function refreshDevices() {}
        function learnJson() { return "{}" }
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
    Component { id: setup; SetupPage { width: root.width; height: root.height } }
    Component { id: sizedTuner; TunerPage { width: root.width; height: root.height } }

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

        // The "?" stands right of the cents text, at its height, and covers neither it nor the hint.
        function besideCents(page) {
            waitForRendering(page)
            wait(50)
            const tip = find(page, function(i) { return i.topic === "tuner.cents" })
            const gauge = tip.parent
            const cents = findChild(gauge, "centsText")
            verify(cents, "no cents text")
            const at = function(item) { return item.mapToItem(gauge, 0, 0, item.width, item.height) }
            const mark = at(tip)
            const value = at(cents)
            const off = mark.y + mark.height / 2 - value.y - value.height / 2
            verify(Math.abs(off) <= 2, "off the cents text by " + off + " px")
            verify(mark.x >= value.x + value.width, "over the cents text or left of it")
            const hint = Array.from(cents.parent.children).pop()
            const line = at(hint)
            verify(mark.x >= line.x + line.width || mark.y >= line.y + line.height
                   || mark.y + mark.height <= line.y, "over the hint")
            verify(mark.x >= 0 && mark.y >= 0 && mark.x + mark.width <= gauge.width
                   && mark.y + mark.height <= gauge.height, "outside the gauge")
        }

        function sizes() {
            return [[480, 660], [1366, 800], [1100, 1300], [480, 560], [480, 640]].map(function(s) {
                return { tag: s[0] + "x" + s[1], width: s[0], height: s[1] }
            })
        }

        function resize(row) {
            root.width = row.width
            root.height = row.height
        }

        function test_centsTipOnTheTuner_data() { return sizes() }
        function test_centsTipOnTheTuner(row) {
            resize(row)
            besideCents(createTemporaryObject(sizedTuner, root))
        }

        function test_centsTipInTheSetup_data() { return sizes() }
        function test_centsTipInTheSetup(row) {
            resize(row)
            const page = createTemporaryObject(setup, root)
            page.step = page.steps.indexOf("level")
            besideCents(page)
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
