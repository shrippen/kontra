import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import Kante

// Under the notes on the practice page: fretboard, level and its advice, hand position, signs.
RowLayout {
    id: footer

    /// The practice page: its next note, hand position, signs and room.
    required property var practice
    readonly property var ctl: applicationWindow().ctl
    readonly property var texts: applicationWindow().texts

    // The file's fingering goes before the suggested one, e.g. "T" over 2; "" without either.
    function fingerOf(note) {
        if (note.finger) {
            return note.finger
        }
        return note.suggestedFinger > 0 ? note.suggestedFinger : ""
    }

    // Only as high as its content: a nested layout fills by default, and in the keyboard
    // view (no fretboard) it took the notes' room (QA 13.10.).
    Layout.fillHeight: false
    // Level and its advice stay at any height, the notes shrink (QA 27.10., S12: P7 at
    // 150 % found neither); a low window leaves out the fretboard only. Its height does not
    // follow play, level or hand: the notes stay put (owner 12.11.).
    visible: !practice.presenting
    spacing: KanteStyle.unit(16)
    ColumnLayout {
        Layout.fillWidth: true
        // The keyboard view has its own keys; a fretboard beside them would only distract.
        visible: practice.fretboardRoom && ctl.fretboardShown
        spacing: KanteStyle.unit(4)
        KanteFretboard {
            Layout.fillWidth: true
            Layout.preferredHeight: KanteStyle.unit(120)
            strings: practice.stringNames.length
            stringNames: practice.stringNames
            frets: 15
            lowStringOnTop: ctl.lowStringOnTop
            leftHanded: ctl.leftHanded
            // The finger is written in the marker (1 index … 4 pinky, T thumb): the file's, else
            // the one the position suggests.
            markers: practice.nextNote ? [{ string: practice.nextNote.string, fret: practice.nextNote.fret, role: "next",
                    label: String(footer.fingerOf(practice.nextNote)) }] : []
            accessibleName: texts.t("fretboard.name")
            markerText: texts.t("fretboard.marker")
        }
    }
    GridLayout {
        id: levels
        // A low window has the height for one row only (B6): level and advice side by side.
        columns: practice.fretboardRoom && !ctl.fretboardShown ? 5 : practice.compact || practice.tight ? 2 : 1
        columnSpacing: KanteStyle.unit(16)
        // Fixed shares, or the advice's length would resize the meter; the advice needs more.
        readonly property bool shared: columns === 2
        readonly property real meterRoom: Math.round((width - columnSpacing) * 0.4)
        Layout.preferredWidth: meter.implicitWidth
        // Beside the fretboard a column; alone in the row (keys view, slim or low window) the
        // whole width; with the fretboard hidden one row of the whole width (owner 12.11.).
        Layout.fillWidth: !practice.fretboardRoom || !ctl.fretboardShown
        // Kontra listens only while playing; before, "−∞ dB · too quiet" read as a fault
        // (QA 14.10.). The meter's place keeps a line saying when it shows.
        // A MIDI keyboard has no level (P5): a line instead of "−∞ dB · too quiet".
        readonly property bool midi: ctl.connection === "midi"
        // Nor during the count-in: nobody plays yet.
        readonly property bool heard: ctl.playing && ctl.countInBeat === 0
        QQC2.Label {
            visible: !parent.heard || parent.midi
            Layout.fillWidth: true
            // Nothing beside it before playing.
            Layout.columnSpan: levels.shared ? 2 : 1
            Layout.preferredHeight: meter.implicitHeight
            verticalAlignment: Text.AlignVCenter
            wrapMode: Text.WordWrap
            // No keyboard plugged in: say so instead of "Kontra reads the keys" (QA 27.10., P5).
            readonly property string input: !parent.midi ? texts.t("level.idle")
                : ctl.midiPortName === "" ? texts.t("level.midi.none") : texts.t("level.midi")
            // "Notes + tab" with the tablature alone: why, where no row is lost to it.
            text: practice.staffLeftOut ? texts.t("practice.staff.low") + " " + input : input
            color: KanteStyle.mutedTextColor
        }
        KanteLevelMeter {
            id: meter
            objectName: "levelMeter"
            visible: parent.heard && !parent.midi
            Layout.fillWidth: !levels.shared
            Layout.preferredWidth: levels.shared ? levels.meterRoom : implicitWidth
            peakDb: ctl.peakDb
            rmsDb: ctl.rmsDb
            clipped: ctl.clipped
            title: texts.t("level.title")
            quietText: texts.t("level.quiet")
            goodText: texts.t("level.good")
            loudText: texts.t("level.loud")
            clipText: texts.t("level.clip")
            accessibleName: texts.t("level.name")
        }
        LevelAdvice {
            objectName: "levelAdvice"
            Layout.fillWidth: true
            visible: !levels.shared || levels.heard && !levels.midi
            listening: ctl.playing && ctl.connection !== "midi"
            brief: practice.compact
            fit: LevelAdvice.Fit.Steady
            onUseLaptopJack: ctl.changeConnection("laptop")
        }
        // Two rows at any time: where the hand is and the finger, then the next shift. Each has
        // its own place, so nothing jumps while they come and go.
        ColumnLayout {
            Layout.fillWidth: true
            Layout.preferredHeight: positionPill.implicitHeight * 2 + spacing
            Layout.fillHeight: false
            spacing: KanteStyle.unit(8)
            visible: practice.fretboardRoom
            RowLayout {
                Layout.fillWidth: true
                Layout.preferredHeight: positionPill.implicitHeight
                KantePill {
                    id: positionPill
                    visible: practice.handPosition > 0
                    status: KantePill.State.Off
                    text: texts.t("fretboard.position", { position: practice.handPosition })
                    Accessible.name: text
                }
                QQC2.Label {
                    objectName: "finger"
                    Layout.fillWidth: true
                    horizontalAlignment: Text.AlignRight
                    elide: Text.ElideRight
                    // Beginners do not know what "0" asks for (QA Q1-06). Not on a damped note,
                    // which the hand has to touch.
                    text: practice.nextNote === null ? ""
                        : practice.nextNote.fret === 0 ? (practice.nextNote.damped ? "" : texts.t("fretboard.open"))
                        : footer.fingerOf(practice.nextNote) === "T" ? texts.t("fretboard.thumb")
                        : footer.fingerOf(practice.nextNote) !== "" ? texts.t("fretboard.finger", { finger: footer.fingerOf(practice.nextNote) }) : ""
                    color: KanteStyle.mutedTextColor
                }
            }
            KantePill {
                id: shiftPill
                visible: practice.shift !== null
                status: KantePill.State.Locked
                text: practice.shift ? texts.t("fretboard.shift", { position: practice.shift.position, bar: practice.shift.bar }) : ""
                Accessible.name: text
                onTextChanged: if (text !== "") Accessible.announce(text)
            }
            Item { Layout.fillHeight: true }
        }
        // The signs of this piece, each with its "?" (LH-LRN-09): lane and notes show them
        // while playing, when a click would come too late.
        Flow {
            Layout.fillWidth: true
            visible: practice.fretboardRoom && (practice.signs.length > 0 || practice.hasChordSymbols)
            spacing: KanteStyle.unit(16)
            Repeater {
                model: practice.signs
                delegate: Row {
                    required property string modelData
                    visible: signTip.entry !== null
                    spacing: KanteStyle.unit(4)
                    KanteTechniqueMark {
                        anchors.verticalCenter: parent.verticalCenter
                        height: KanteStyle.unit(18)
                        width: implicitWidth
                        technique: modelData
                    }
                    QQC2.Label {
                        anchors.verticalCenter: parent.verticalCenter
                        text: signTip.term
                        color: KanteStyle.mutedTextColor
                    }
                    TermTip {
                        id: signTip
                        anchors.verticalCenter: parent.verticalCenter
                        topic: "technique." + modelData
                    }
                }
            }
            Row {
                visible: practice.hasChordSymbols && chordTip.entry !== null
                // Keeps its room when a low window shows no staff: whether it fits depends on it.
                opacity: practice.staffLeftOut ? 0 : 1
                enabled: opacity > 0
                spacing: KanteStyle.unit(4)
                QQC2.Label {
                    anchors.verticalCenter: parent.verticalCenter
                    text: chordTip.term
                    color: KanteStyle.mutedTextColor
                }
                TermTip {
                    id: chordTip
                    anchors.verticalCenter: parent.verticalCenter
                    topic: "lane.chord"
                }
            }
        }
        // Hides the fretboard: the notes take its room (owner 12.11.); remembered.
        KanteButton {
            visible: practice.fretboardRoom
            emphasis: KanteButton.Emphasis.Quiet
            text: ctl.fretboardShown ? texts.t("fretboard.hide") : texts.t("fretboard.show")
            onClicked: ctl.changeFretboard(!ctl.fretboardShown)
        }
    }
}
