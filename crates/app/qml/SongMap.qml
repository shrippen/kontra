import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import Kante

// Song map (LH-FOR-06): hits per bar over the last runs (`songMapJson` in appcore); dragging
// over bars chooses them. Between runs only: before the first run there is none, and while
// playing its place stays empty, so the notes below do not jump at the start.
ColumnLayout {
    id: songMap

    signal chosen(int from, int to)

    readonly property var ctl: applicationWindow().ctl
    readonly property var texts: applicationWindow().texts
    property var summary: ({ values: [], labels: [], tips: [], loop: null, played: false })
    /// The place shows it (not presenting, room enough).
    property bool shown: true

    function refresh() {
        summary = JSON.parse(ctl.songMap())
    }

    visible: shown && summary.played
    opacity: ctl.playing ? 0 : 1
    enabled: !ctl.playing
    spacing: KanteStyle.unit(4)
    Component.onCompleted: refresh()

    Connections {
        target: songMap.ctl
        function onPlayingChanged() {
            if (!songMap.ctl.playing) {
                songMap.refresh()
            }
        }
        function onArrangementLoaded() { songMap.refresh() }
        function onLoopStartChanged() { songMap.refresh() }
    }

    KanteHud { fullText: songMap.texts.t("songmap.title"); color: KanteStyle.mutedTextColor }
    KanteSongMap {
        Layout.fillWidth: true
        values: songMap.summary.values
        labels: songMap.summary.labels
        tips: songMap.summary.tips
        selectionFrom: songMap.summary.loop ? songMap.summary.loop[0] : -1
        selectionTo: songMap.summary.loop ? songMap.summary.loop[1] : -1
        accessibleName: songMap.texts.t("songmap.name")
        Accessible.description: songMap.texts.t("songmap.hint")
        onRangeChosen: (from, to) => songMap.chosen(from, to)
    }
    // What the heights mean, for those who see them; a screen reader has it at the map.
    QQC2.Label {
        Layout.fillWidth: true
        text: songMap.texts.t("songmap.hint")
        wrapMode: Text.WordWrap
        font: KanteStyle.smallFont
        color: KanteStyle.mutedTextColor
        Accessible.ignored: true
    }
}
