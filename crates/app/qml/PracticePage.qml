import QtQuick
import QtCore
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import QtQuick.Dialogs
import org.kde.kirigami as Kirigami
import Kante

// Practice (LH-MOD-01..05, LH-ANZ-01..05): mode, view, the running notes, transport.
Kirigami.Page {
    id: page

    readonly property var ctl: applicationWindow().ctl
    readonly property var texts: applicationWindow().texts
    readonly property var modes: JSON.parse(ctl.choicesJson()).mode
    readonly property var views: JSON.parse(ctl.choicesJson()).view

    // The notes as loaded; live states go to the views one by one (setNoteState) and are kept
    // here too, so a view that gets its notes later (view switch) can catch up.
    property var notes: []
    // The technique signs in this piece, once each (the key under the fretboard).
    readonly property var signs: {
        var found = []
        for (var i = 0; i < notes.length; i++) {
            var t = notes[i].technique
            if (t && found.indexOf(t) < 0) {
                found.push(t)
            }
        }
        return found
    }
    // Chord symbols stand over the notation only.
    readonly property bool hasChordSymbols: (ctl.view === "notation" || ctl.view === "combined")
        && bars.some(function(b) { return b.chord })
    property var bars: JSON.parse(ctl.barsJson)
    // The notation view: the same notes as written for bass, rests, key signature.
    property var staff: JSON.parse(ctl.staffJson)
    property var states: ({})
    // A blind probe (DIDAKTIK I1) shows bars and cursor only; the marks come back after it. So
    // does each call with its answer until two failed tries at it (LH-LRN-19).
    readonly property TabCover cover: TabCover {
        hidden: ctl.callHidden
        all: ctl.probing
        times: page.notes.map(function(n) { return n.time })
    }
    readonly property var shown: cover.uncovered(notes)
    readonly property var shownStaff: cover.uncovered(staff.notes)
    // Technique results by note (LH-BEW-06), kept like `states` for views that load later.
    property var techniques: ({})
    // Play mode marks quietly or not at all (setting); the other modes mark fully.
    readonly property int marks: ctl.mode !== "play" || ctl.playMarks === "full" ? KanteTabLane.Marks.Full
                               : ctl.playMarks === "off" ? KanteTabLane.Marks.Off : KanteTabLane.Marks.Quiet
    // Only the views that exist: the chosen one of the lazy views is loaded (see their Loaders).
    readonly property var noteViews: [lane, tabStaff, bassLoader.item].concat(
        combinedLoader.item ? combinedLoader.item.views : [], keysLoader.item ? keysLoader.item.views : [])
        .filter(function(view) { return view })

    // Kirigami pages paint the platform background; Kante's ground replaces it.
    background: Rectangle { color: KanteStyle.backgroundColor }

    title: ctl.title
    padding: KanteStyle.unit(12)

    property bool summaryReady: false

    // A new layout of a run that goes on (transposed, LH-WIE-02): the states stay and the views
    // catch up with them; otherwise a new piece or run starts clean.
    function reset() {
        summaryReady = false
        notes = JSON.parse(ctl.notesJson)
        bars = JSON.parse(ctl.barsJson)
        staff = JSON.parse(ctl.staffJson)
        if (!ctl.runKept) {
            states = {}
            techniques = {}
        }
    }

    // Re-applies the live states after `view` got a new notes list (which clears them).
    // Called through a fresh closure: Qt.callLater merges calls of the same function.
    function catchUp(view) {
        for (var key in states) {
            view.setNoteState(cover.places[key], states[key])
        }
        page.showTechniques(view)
    }

    // Technique results onto a view that draws technique signs (tab lane, tab, notation).
    function showTechniques(view) {
        if (typeof view.setTechniqueResult !== "function") {
            return
        }
        for (var key in techniques) {
            view.setTechniqueResult(cover.places[key], techniques[key])
        }
    }

    function barAt(time) {
        var index = 0
        for (var i = 0; i < bars.length; i++) {
            if (bars[i].time <= time) {
                index = i
            }
        }
        return index
    }

    Component.onCompleted: {
        reset()
        if (ctl.startPresenting) {
            present(true)
        }
    }

    // Keyboard (LH-NF-07, QA P7/P2): the transport keys work on the whole page, not only with
    // focus in the transport bar; modes 1–4, views Alt+1–5. Not while typing in a field.
    readonly property bool keysFree: {
        var item = applicationWindow().activeFocusItem
        return !(item && item.hasOwnProperty("cursorPosition"))
    }
    // A bar typed into a workshop field ends with Return (taken) or Escape (dropped): the keys go
    // back to the page; before, K and the foot switch stayed dead (QA 27.10., P2 Jens).
    function endField() { keySink.forceActiveFocus() }
    function cancelField(spin) {
        // The typed text goes before the field lets go (it takes its text then); a binding
        // again after, so the field follows the loop when it moves later.
        spin.contentItem.text = spin.textFromValue(spin.value, spin.locale)
        keySink.forceActiveFocus()
        spin.contentItem.text = Qt.binding(function() { return spin.displayText })
    }
    // The page is a focus scope: focused itself, it hands the focus back to the field.
    Item { id: keySink }

    // Foot switches emulate a keyboard and mostly send PageDown/PageUp: play and rewind.
    Shortcut { sequences: ["K", "PgDown"]; enabled: page.keysFree; onActivated: ctl.togglePlay() }
    Shortcut { sequence: "N"; enabled: page.keysFree && ctl.nextTitle !== ""; onActivated: applicationWindow().openNext() }
    Shortcut { sequences: ["Home", "PgUp"]; enabled: page.keysFree; onActivated: ctl.rewind() }
    // Loop start and end at the current bar; "," and "." for layouts where brackets need AltGr.
    Shortcut { sequences: ["[", ","]; enabled: page.keysFree; onActivated: ctl.loopEdge("start") }
    Shortcut { sequences: ["]", "."]; enabled: page.keysFree; onActivated: ctl.loopEdge("end") }
    Shortcut { sequence: "L"; enabled: page.keysFree; onActivated: transport.loopToggled() }
    Shortcut { sequence: "M"; enabled: page.keysFree; onActivated: ctl.changeOptions(!ctl.metronome, ctl.reference, ctl.lowStringOnTop) }
    Shortcut { sequence: "C"; enabled: page.keysFree; onActivated: ctl.changeCountIn(!ctl.countIn) }
    Shortcut { sequence: "X"; enabled: page.keysFree && !page.presenting; onActivated: mixerButton.toggle() }
    Shortcut { sequences: ["+", "="]; enabled: page.keysFree; onActivated: ctl.changeSpeed(Math.min(1.5, ctl.speed + 0.05)) }
    Shortcut { sequence: "-"; enabled: page.keysFree; onActivated: ctl.changeSpeed(Math.max(0.25, ctl.speed - 0.05)) }
    Repeater {
        model: page.modes.length
        delegate: Item {
            Shortcut { sequence: String(index + 1); enabled: page.keysFree; onActivated: ctl.changeMode(page.modes[index]) }
        }
    }
    // Every view, the keyboard (Alt+5) included (QA 27.10.: it had no key).
    Repeater {
        model: page.views.length
        delegate: Item {
            Shortcut { sequence: "Alt+" + (index + 1); onActivated: ctl.changeView(page.views[index]) }
        }
    }

    Connections {
        target: ctl
        function onArrangementLoaded() { page.reset() }
        function onNoteJudged(index, state, offsetMs, cents) {
            page.states[index] = state
            // Cents go along in full marks (LH-BEW-05); views that take no third argument ignore it.
            var shownCents = page.marks === KanteTabLane.Marks.Full && (state === "hit" || state === "offpitch") ? cents : undefined
            for (var i = 0; i < page.noteViews.length; i++) {
                page.noteViews[i].setNoteState(page.cover.places[index], state, shownCents)
            }
        }
        function onNoteTechnique(index, technique, result) {
            page.techniques[index] = result
            for (var i = 0; i < page.noteViews.length; i++) {
                var view = page.noteViews[i]
                if (typeof view.setTechniqueResult === "function") {
                    view.setTechniqueResult(page.cover.places[index], result)
                }
            }
        }
        // Play mode just plays (LH-MOD-01, round 6): the summary only on request.
        function onFinished() {
            if (ctl.mode === "play") {
                page.summaryReady = true
                summaryButton.Accessible.announce(texts.t("summary.ready"))
            } else {
                summary.open()
            }
        }
        // The loop begins again: the next pass starts clean. Kept, the notes ahead showed the last
        // pass's marks before they were played (QA 14.10., workshop).
        function onWrapped() {
            page.states = {}
            page.techniques = {}
            for (var i = 0; i < page.noteViews.length; i++) {
                page.noteViews[i].resetStates()
            }
        }
        // Play by key or foot switch leaves the summary, too.
        function onPlayingChanged() {
            if (!ctl.playing) {
                return
            }
            page.summaryReady = false
            summary.close()
        }
        function onModeChanged() { page.summaryReady = false }
    }

    readonly property var times: bars.map(function(b) { return b.time })
    // Most onsets in one bar: tablature gives dense bars room (sixteenths with ghost notes ran
    // together, QA 13.10.). Chords count once, rolled ones too.
    readonly property int densestBar: {
        var most = 0, bar = 0, count = 0, last = -1
        for (var i = 0; i < notes.length; i++) {
            var t = notes[i].time
            while (bar + 1 < times.length && times[bar + 1] <= t) {
                bar++
                count = 0
            }
            var rolled = last >= 0 && t - last <= barRoom.rolled
            last = t
            if (rolled) {
                continue
            }
            count++
            most = Math.max(most, count)
        }
        return most
    }
    // Room per onset in the tablature, ghost note brackets included.
    readonly property real tabNoteWidth: KanteStyle.unit(26) * presentScale
    // What the signs at the notes take on top of that (review #453).
    readonly property BarRoom barRoom: BarRoom {
        notes: page.notes
        staffNotes: page.staff.notes
        bars: page.bars
    }
    readonly property var stringNames: JSON.parse(ctl.stringNamesJson)
    // Keyboard view (J-E1): the instrument's range and the note names in the user's language.
    readonly property var keys: JSON.parse(ctl.keyRangeJson)
    // Backing track without bass (LH-BIB-09): {available, state, progress, text, installText}.
    readonly property var stems: ctl.stemsJson !== "" ? JSON.parse(ctl.stemsJson) : ({ state: "none" })
    // From the lane's notes, not its position: a hidden lane stands still.
    readonly property int nextIndex: ctl.holdingIndex >= 0 ? ctl.holdingIndex : cover.noteAt(lane.firstAtOrAfter(ctl.position))
    readonly property var nextNote: cover.places[nextIndex] >= 0 ? notes[nextIndex] : null
    // Hand position (LH-ANZ-05) and the next change of it, shown at least one bar ahead.
    readonly property int handPosition: nextNote ? nextNote.position : 0
    readonly property var shift: positionShift(nextIndex, ctl.position)

    // The first note from `from` on whose position differs, if it starts within a bar from `now`.
    function positionShift(from, now) {
        if (!(cover.places[from] >= 0) || bars.length === 0) {
            return null
        }
        var bar = barAt(now)
        var length = bar + 1 < bars.length ? bars[bar + 1].time - bars[bar].time : bars[bar].time - (bar > 0 ? bars[bar - 1].time : 0)
        var horizon = Math.max(now, notes[from].time) + Math.max(length, 0.5)
        for (var i = from + 1; cover.places[i] >= 0 && notes[i].time <= horizon; i++) {
            // 0: no position, e.g. open strings only or a written finger that leaves none.
            if (notes[i].position > 0 && notes[i].position !== notes[from].position) {
                return { position: notes[i].position, bar: bars[barAt(notes[i].time)].number }
            }
        }
        return null
    }

    // Small screens and beamers (QA P4: 1280×720 at 150 %): the title gets its own row and the
    // fretboard makes room for the notes (the level stays, S12).
    readonly property bool narrow: width < KanteStyle.unit(1000)
    // Half a laptop screen (beside a video or a tab): one column, no fretboard (QA 13.10.).
    readonly property bool slim: width < KanteStyle.unit(700)
    // Low page: the workshop's extra rows make it low earlier (QA 14.11., J-C12: lane 60 px at 792),
    // so do two staffs above each other, more where the settings wrap (review #401).
    readonly property int lowBelow: {
        const workshop = ctl.mode === "workshop"
        if (ctl.view !== "combined") {
            return workshop ? 820 : 560
        }
        return (workshop ? 900 : 790) + (narrow ? 90 : 0)
    }
    readonly property bool compact: height < KanteStyle.unit(lowBelow)
    // Too low even then: the tablature stays alone.
    readonly property bool staffLeftOut: combinedLoader.item !== null && !combinedLoader.item.staffFits
    // Height the notes keep, readable from the stool (QA Q2-01): a staff over a tablature needs
    // more; a low window has less to give (S12).
    readonly property real notesRoom: KanteStyle.unit(height < KanteStyle.unit(650) ? 130
        : ctl.view === "combined" ? 290 : 170)
    // The setting rows and the notes leave no height for the fretboard (padding, title, footer
    // with fretboard, transport and gaps take about 350).
    readonly property bool tight: controlRows.contentHeight + notesRoom + KanteStyle.unit(350) > height
    // Room for the fretboard under the notes: not in the keys view, a slim or low window.
    readonly property bool fretboardRoom: ctl.view !== "keys" && !slim && !compact && !tight
    // A low window (QA 28.10., P4 at 1280×720, 150 %): transpose, timing aim and density stay
    // folded, so tab and staff keep their height; in the workshop also target tempo, kept loops
    // and the block choice (B6, P7 at 200 %). Bars and pass stay. The player unfolds them; a run
    // does not, the notes stay put (owner 12.11.).
    property bool unfolded: false
    readonly property bool lean: compact && !unfolded
    // Five views as buttons need about 470 px: below this width a list, so modes, view and
    // transposing share one row (QA 14.10., 1280 px with the sidebar).
    readonly property bool viewsAsList: width < KanteStyle.unit(1300)

    // Presentation (LH-ANZ-09, P4 at the beamer): full screen, only title, notes and transport;
    // staff lines half as large again, the lane grows with the room. F5 toggles, Esc ends.
    readonly property bool presenting: applicationWindow().presenting
    // Simple view (LH-ANZ-11): transpose, timing aim, density, blocks, backing and presentation
    // stay away; a beginner sees mode, view, tempo and the exercise's aim (QA 27.10., L6).
    readonly property bool simple: ctl.simpleView
    readonly property string goal: ctl.title !== "" ? ctl.loadedGoal() : ""
    readonly property real presentScale: presenting ? 1.5 : 1
    function present(on) { applicationWindow().presenting = on }
    Shortcut { sequence: "F5"; onActivated: page.present(!page.presenting) }
    Shortcut { sequence: "Escape"; enabled: page.presenting && !summary.shown; onActivated: page.present(false) }
    // The summary closes like a dialog (QA 13.10.: only a click closed it).
    Shortcut { sequence: "Escape"; enabled: summary.shown; onActivated: summary.close() }
    Component.onDestruction: present(false)

    // Nothing open yet (QA 14.10.: an empty lane with live buttons): the ways to a piece.
    ColumnLayout {
        anchors.fill: parent
        visible: !ctl.loaded
        spacing: KanteStyle.unit(16)
        KanteHeading { text: texts.t("nav.practice"); pageTitle: true }
        KanteEmptyState {
            Layout.fillWidth: true
            title: texts.t("practice.empty.title")
            text: texts.t("practice.empty.text")
            Row {
                spacing: KanteStyle.unit(8)
                KanteButton {
                    text: texts.t("practice.empty.exercises")
                    emphasis: KanteButton.Emphasis.Primary
                    onClicked: applicationWindow().show("exercises")
                }
                KanteButton {
                    text: texts.t("practice.empty.library")
                    onClicked: applicationWindow().show("library")
                }
            }
        }
        Item { Layout.fillHeight: true }
    }

    ColumnLayout {
        id: pageContent
        anchors.fill: parent
        visible: ctl.loaded
        // Under the summary nothing takes the focus (QA 27.10., P7: Tab went through 18 hidden
        // controls before "close").
        enabled: !summary.shown
        spacing: KanteStyle.unit(10)

        // The piece's title on a row of its own (QA 14.10.: beside modes and views it was cut
        // to "Groove Viertel auf einem Akkord in…"); the page's own actions beside it.
        RowLayout {
            Layout.fillWidth: true
            spacing: KanteStyle.unit(8)
            ColumnLayout {
                Layout.fillWidth: true
                spacing: 0
                KanteHeading { text: ctl.title; pageTitle: true; Layout.fillWidth: true; elide: Text.ElideRight }
                QQC2.Label { text: ctl.artist; visible: ctl.artist !== ""; color: KanteStyle.mutedTextColor }
                // What the exercise trains, e.g. "Ziel: nur der Anschlag zählt" (QA 27.10., L6).
                GoalLine {
                    goal: page.goal
                    visible: page.goal !== "" && !page.presenting
                    Layout.fillWidth: true
                }
                // Kontra picks the bass track itself; another can be chosen (QA P2 R9).
                RowLayout {
                    readonly property var tracks: JSON.parse(ctl.tracksJson)
                    visible: tracks.names.length > 1 && !page.presenting
                    QQC2.Label { text: texts.t("track.label"); color: KanteStyle.mutedTextColor }
                    KanteComboBox {
                        Layout.preferredWidth: KanteStyle.unit(220)
                        Accessible.name: texts.t("track.label")
                        model: parent.tracks.names
                        currentIndex: parent.tracks.current
                        onActivated: function(index) { ctl.switchTrack(index) }
                    }
                }
            }
            // Play mode: the run is over, the summary waits behind a button. In the title's row, so
            // it moves no notes when it comes or goes (owner 12.11.).
            KanteButton {
                id: summaryButton
                visible: page.summaryReady && !summary.shown
                Layout.alignment: Qt.AlignTop
                text: texts.t("summary.show")
                emphasis: KanteButton.Emphasis.Primary
                Accessible.description: texts.t("summary.ready")
                onClicked: summary.open()
            }
            // Setlist (LH-BIB-04, J-B1: next song in at most two clicks; also the N key).
            KanteButton {
                objectName: "nextPiece"; Layout.alignment: Qt.AlignTop
                visible: ctl.nextTitle !== "" && !page.presenting
                text: texts.t("setlist.next", { title: ctl.nextTitle })
                emphasis: KanteButton.Emphasis.Primary
                onClicked: applicationWindow().openNext()
            }
            // A backing track is for some (P2); without one its row stays away (QA 14.10.).
            KanteToolButton {
                id: backingButton
                visible: ctl.backingName === "" && !page.presenting && !page.simple
                Layout.alignment: Qt.AlignTop
                Layout.preferredHeight: KanteStyle.heightMedium
                text: texts.t("backing.choose")
                display: QQC2.AbstractButton.TextOnly
                implicitWidth: Math.ceil(leftPadding + backingWords.advanceWidth + rightPadding + KanteStyle.unit(2))
                focusPolicy: Qt.StrongFocus
                Accessible.name: text
                QQC2.ToolTip.text: texts.t("backing.hint")
                QQC2.ToolTip.visible: hovered
                onClicked: page.openBacking()
                TextMetrics { id: backingWords; font: backingButton.font; text: backingButton.text }
            }
            KanteToolButton {
                id: presentButton
                // Only the narrowest pages leave it out (F5 still works); at a beamer with 853 px it
                // is what the teacher looks for (QA 27.10., P4).
                visible: (page.width >= KanteStyle.unit(560) && !page.simple) || page.presenting
                Layout.alignment: Qt.AlignTop
                Layout.preferredHeight: KanteStyle.heightMedium
                text: page.presenting ? texts.t("present.end") : texts.t("present.start")
                display: QQC2.AbstractButton.TextOnly
                implicitWidth: Math.ceil(leftPadding + presentWords.advanceWidth + rightPadding + KanteStyle.unit(2))
                focusPolicy: Qt.StrongFocus
                Accessible.name: text
                QQC2.ToolTip.text: texts.t("present.hint")
                QQC2.ToolTip.visible: hovered
                onClicked: page.present(!page.presenting)
                TextMetrics { id: presentWords; font: presentButton.font; text: presentButton.text }
            }
            KanteToolButton {
                id: mixerButton
                visible: !page.presenting
                Layout.alignment: Qt.AlignTop
                Layout.preferredHeight: KanteStyle.heightMedium
                text: texts.t("mixer.title")
                display: QQC2.AbstractButton.TextOnly
                implicitWidth: Math.ceil(leftPadding + mixerWords.advanceWidth + rightPadding + KanteStyle.unit(2))
                checkable: true
                checked: ctl.showMixer
                focusPolicy: Qt.StrongFocus
                Accessible.name: text
                Accessible.description: QQC2.ToolTip.text
                QQC2.ToolTip.text: texts.t("mixer.button.hint")
                QQC2.ToolTip.visible: hovered
                TextMetrics { id: mixerWords; font: mixerButton.font; text: mixerButton.text }
            }
            KanteToolButton {
                visible: !page.presenting && !page.simple
                Layout.alignment: Qt.AlignTop
                Layout.preferredHeight: KanteStyle.heightMedium
                text: "?"
                focusPolicy: Qt.StrongFocus
                Accessible.name: texts.t("keys.title")
                QQC2.ToolTip.text: texts.t("keys.open")
                QQC2.ToolTip.visible: hovered
                onClicked: applicationWindow().showKeys()
            }
        }

        // Where the notes would get too small, these rows give way and scroll (QA Q2-01).
        ScrollRows {
            id: controlRows
            objectName: "controlRows"
            Layout.fillWidth: true
            Layout.fillHeight: true
            Layout.minimumHeight: Math.min(implicitHeight, KanteStyle.heightMedium)
            Layout.maximumHeight: implicitHeight
            spacing: pageContent.spacing

            // How to play and what to see: modes, then views (a list where five do not fit).
            Flow {
                Layout.fillWidth: true
                visible: !page.presenting
                spacing: KanteStyle.unit(12)
                KanteSegmented {
                    Accessible.name: texts.t("mode.title")
                    model: page.modes.map(function(m) { return texts.t("mode." + m) })
                    tooltips: page.modes.map(function(m) { return texts.t("mode." + m + ".hint") })
                    readonly property int chosen: Math.max(0, page.modes.indexOf(ctl.mode))
                    currentIndex: chosen
                    // A click replaces the binding; the mode also changes from outside (QA Q2-05).
                    onActivated: function(index) {
                        ctl.changeMode(page.modes[index])
                        currentIndex = Qt.binding(function() { return chosen })
                    }
                }
                KanteSegmented {
                    visible: !page.viewsAsList
                    Accessible.name: texts.t("view.title")
                    model: page.views.map(function(v) { return texts.t("view." + v) })
                    tooltips: page.views.map(function(v) { return v === "lane" ? texts.t("view.lane.hint") : "" })
                    readonly property int chosen: Math.max(0, page.views.indexOf(ctl.view))
                    currentIndex: chosen
                    // A click replaces the binding; the view also changes from outside (QA Q2-05).
                    onActivated: function(index) {
                        ctl.changeView(page.views[index])
                        currentIndex = Qt.binding(function() { return chosen })
                    }
                }
                // Narrow windows (P4 at 1280×720, 150 %): five views do not fit next to the modes.
                KanteComboBox {
                    visible: page.viewsAsList
                    // Low: "more settings" fits beside it, one row more for the notes (review #408).
                    width: KanteStyle.unit(page.lean ? 140 : 200)
                    Accessible.name: texts.t("view.title")
                    Accessible.description: ctl.view === "lane" ? texts.t("view.lane.hint") : ""
                    model: page.views.map(function(v) { return texts.t("view." + v) })
                    QQC2.ToolTip.text: Accessible.description
                    QQC2.ToolTip.visible: hovered && ctl.view === "lane"
                    currentIndex: Math.max(0, page.views.indexOf(ctl.view))
                    onActivated: function(index) { ctl.changeView(page.views[index]) }
                }
                // Transpose (LH-WIE-02): piece and backing move together; the notes are laid out
                // again. Beside modes and views, so the notes keep the height (QA 13.10.). Stays while
                // playing: a singer asks for it in the middle of the song (J-D1).
                Row {
                visible: !page.simple && !page.lean
                height: KanteStyle.heightMedium
                spacing: KanteStyle.unit(8)
                KanteHud {
                    anchors.verticalCenter: parent.verticalCenter
                    fullText: texts.t("transpose.title")
                    color: KanteStyle.mutedTextColor
                }
                KanteSpinBox {
                    anchors.verticalCenter: parent.verticalCenter
                    from: -ctl.transposeMax
                    to: ctl.transposeMax
                    value: ctl.transpose
                    Accessible.name: texts.t("transpose.title")
                    textFromValue: function(value) {
                        return value === 0 ? texts.t("transpose.none")
                            : texts.t("transpose.semitones", { n: (value > 0 ? "+" : "") + value })
                    }
                    onValueModified: ctl.changeTranspose(value)
                }
                KanteInfoTip {
                    anchors.verticalCenter: parent.verticalCenter
                    term: texts.t("transpose.title")
                    info: texts.t("transpose.hint")
                    accessibleName: texts.t("help.about", { term: texts.t("transpose.title") })
                }
                }
                // Aim against the beat (LH-BEW-08, DIDAKTIK I5): the summary says if the run held it.
                BetweenRuns {
                    visible: !page.simple && !page.lean
                    readonly property var pockets: JSON.parse(ctl.choicesJson()).pocket
                    KanteHud {
                        anchors.verticalCenter: parent.verticalCenter
                        fullText: texts.t("pocket.title")
                        color: KanteStyle.mutedTextColor
                    }
                    KanteComboBox {
                        anchors.verticalCenter: parent.verticalCenter
                        width: KanteStyle.unit(170)
                        Accessible.name: texts.t("pocket.title")
                        model: parent.pockets.map(function(p) { return texts.t("pocket." + p) })
                        currentIndex: Math.max(0, parent.pockets.indexOf(ctl.pocket))
                        onActivated: function(index) { ctl.changePocket(parent.pockets[index]) }
                    }
                    KanteInfoTip {
                        anchors.verticalCenter: parent.verticalCenter
                        term: texts.t("pocket.title")
                        info: texts.t("pocket.hint")
                        accessibleName: texts.t("help.about", { term: texts.t("pocket.title") })
                    }
                }
                // A thinned copy says so where the density row is not shown: the simple view, a low
                // window (QA Q1-18), with the way back to all notes.
                Row {
                    objectName: "thinned"
                    visible: ctl.density < 100 && !densityRow.visible && !ctl.call
                    height: KanteStyle.heightMedium
                    spacing: KanteStyle.unit(8)
                    QQC2.Label {
                        anchors.verticalCenter: parent.verticalCenter
                        text: texts.t("density.thinned", { percent: ctl.density })
                        color: KanteStyle.textColor
                    }
                    KanteButton {
                        objectName: "allNotes"
                        anchors.verticalCenter: parent.verticalCenter
                        enabled: !ctl.playing
                        text: texts.t("density.all")
                        emphasis: KanteButton.Emphasis.Quiet
                        onClicked: ctl.changeDensity(100, ctl.densityFixed ? "fixed" : "free")
                    }
                }
                KanteButton {
                    visible: page.compact
                    checkable: true
                    checked: page.unfolded
                    emphasis: KanteButton.Emphasis.Quiet
                    text: page.unfolded ? texts.t("practice.fold") : texts.t("practice.unfold")
                    onToggled: page.unfolded = checked
                }
            }

            BackingRows {
                Layout.fillWidth: true
                practice: page
            }

            // Workshop (LH-MOD-04): which bars, and how the tempo follows the hit rate (target band).
            RowLayout {
                id: workshopRow
                Layout.fillWidth: true
                visible: ctl.mode === "workshop" && !page.presenting
                spacing: KanteStyle.unit(8)
                readonly property int fromBar: ctl.loopStart >= 0 ? page.barAt(ctl.loopStart) + 1 : 0
                readonly property int toBar: ctl.loopEnd >= 0 ? page.barAt(ctl.loopEnd - 0.001) + 1 : 0
                property string lastChange: ""
                Component.onCompleted: ctl.startWorkshopLoop()

                KanteHud { fullText: texts.t("workshop.bars"); color: KanteStyle.mutedTextColor }
                KanteSpinBox {
                    id: fromSpin
                    from: 1
                    to: Math.max(1, page.bars.length)
                    value: Math.max(1, workshopRow.fromBar)
                    editable: true
                    Accessible.name: texts.t("workshop.from")
                    onValueModified: ctl.loopBars(value - 1, Math.max(value, toSpin.value) - 1)
                    // The field passes Return on after taking the value; also when it was not valid.
                    Keys.onReturnPressed: page.endField()
                    Keys.onEnterPressed: page.endField()
                    Keys.onEscapePressed: page.cancelField(fromSpin)
                }
                QQC2.Label { text: texts.t("workshop.to"); color: KanteStyle.textColor }
                KanteSpinBox {
                    id: toSpin
                    from: 1
                    to: Math.max(1, page.bars.length)
                    value: Math.max(1, workshopRow.toBar > 0 ? workshopRow.toBar : fromSpin.value)
                    editable: true
                    Accessible.name: texts.t("workshop.until")
                    onValueModified: ctl.loopBars(Math.min(fromSpin.value, value) - 1, value - 1)
                    // The field passes Return on after taking the value; also when it was not valid.
                    Keys.onReturnPressed: page.endField()
                    Keys.onEnterPressed: page.endField()
                    Keys.onEscapePressed: page.cancelField(toSpin)
                }
                QQC2.Label {
                    // Fills the row: tied to its own width it wrapped "Tempo 100 / %" after the
                    // text grew (QA 14.10.).
                    Layout.fillWidth: true
                    wrapMode: Text.WordWrap
                    color: KanteStyle.textColor
                    text: {
                        var band = texts.t("workshop.band", { low: Math.round(ctl.bandLow * 100), high: Math.round(ctl.bandHigh * 100) })
                        var speed = texts.t("workshop.speed", { percent: Math.round(ctl.speed * 100) })
                        if (ctl.loopStart < 0)
                            return texts.t("workshop.choose") + " · " + band
                        if (ctl.passRate < 0)
                            return band + " · " + speed
                        return texts.t("workshop.pass", { n: ctl.passes, percent: Math.round(ctl.passRate * 100) })
                            + " · " + band + " · " + speed
                            + (workshopRow.lastChange !== "" ? " · " + workshopRow.lastChange : "")
                    }
                }
                KanteInfoTip {
                    term: texts.t("help.band.term")
                    accessibleName: texts.t("help.about", { term: texts.t("help.band.term") })
                    info: texts.t("help.band", { low: Math.round(ctl.bandLow * 100), high: Math.round(ctl.bandHigh * 100) })
                }
                // Blind probe (DIDAKTIK I1): the bars once without notes; the summary compares.
                KanteButton {
                    visible: ctl.loopStart >= 0
                    enabled: !ctl.playing
                    text: texts.t("probe.start")
                    emphasis: KanteButton.Emphasis.Quiet
                    Accessible.description: texts.t("probe.start.hint")
                    onClicked: ctl.startProbe()
                }
                KanteInfoTip {
                    visible: ctl.loopStart >= 0
                    term: texts.t("probe.start")
                    accessibleName: texts.t("help.about", { term: texts.t("probe.start") })
                    info: texts.t("probe.start.hint")
                }
                Item { Layout.fillWidth: true }
                Connections {
                    target: ctl
                    function onPassComplete(clean, hitRate) {
                        workshopRow.lastChange = hitRate > ctl.bandHigh ? texts.t("workshop.above")
                            : hitRate < ctl.bandLow ? texts.t("workshop.below") : texts.t("workshop.inside")
                    }
                    function onModeChanged() {
                        workshopRow.lastChange = ""
                        ctl.startWorkshopLoop()
                    }
                    function onArrangementLoaded() { ctl.startWorkshopLoop() }
                }
            }

            // Between runs: where the piece stands, bar by bar; dragging sets the loop (LH-FOR-06).
            SongMap {
                Layout.fillWidth: true
                shown: !page.presenting && !page.lean
                onChosen: (from, to) => ctl.loopBars(from, to)
            }

            // Kept loops and target tempo of the piece (LH-BIB-07, Runde 15): a teacher sets them, a
            // Kontra package hands them on. A chip loops its bars; the cross drops it.
            Flow {
                id: loopsRow
                Layout.fillWidth: true
                visible: ctl.mode === "workshop" && !page.presenting && !page.lean
                spacing: KanteStyle.unit(8)
                readonly property var loops: JSON.parse(ctl.savedLoopsJson)
                function barsText(loop) {
                    return loop.from === loop.to ? texts.t("workshop.loop.bar", { from: loop.from + 1 })
                        : texts.t("workshop.loop.bars", { from: loop.from + 1, to: loop.to + 1 })
                }

                KanteHud { fullText: texts.t("workshop.target"); color: KanteStyle.mutedTextColor }
                KanteSpinBox {
                    id: targetSpin
                    from: 25
                    to: 150
                    stepSize: 5
                    value: Math.round(ctl.targetSpeed * 100)
                    editable: true
                    textFromValue: function(v) { return v + " %" }
                    valueFromText: function(t) { return parseInt(t) }
                    Accessible.name: texts.t("workshop.target.name")
                    onValueModified: ctl.changeTargetSpeed(value / 100)
                    Keys.onReturnPressed: page.endField()
                    Keys.onEnterPressed: page.endField()
                    Keys.onEscapePressed: page.cancelField(targetSpin)
                }
                KanteButton {
                    enabled: ctl.loopStart >= 0
                    text: texts.t("workshop.loop.save")
                    emphasis: KanteButton.Emphasis.Quiet
                    Accessible.description: texts.t("workshop.loop.save.hint")
                    onClicked: ctl.saveLoop()
                }
                KanteHud {
                    visible: loopsRow.loops.length > 0
                    fullText: texts.t("workshop.loops")
                    color: KanteStyle.mutedTextColor
                }
                Repeater {
                    model: loopsRow.loops
                    delegate: KanteChip {
                        required property var modelData
                        required property int index
                        text: loopsRow.barsText(modelData)
                        // Filled while its bars are the loop (the bar fields say the same in numbers).
                        checked: workshopRow.fromBar === modelData.from + 1 && workshopRow.toBar === modelData.to + 1
                        removable: true
                        removeText: texts.t("workshop.loop.remove", { bars: text })
                        onClicked: ctl.loopBars(modelData.from, modelData.to)
                        onRemoveRequested: ctl.removeLoop(index)
                    }
                }
            }

            // Building blocks (DIDAKTIK I6, LH-MOD-08): the bars in blocks, joined step by step.
            Flow {
                id: chainRow
                Layout.fillWidth: true
                // Lean: only the step reached ("block 2 of 4") stays.
                visible: ctl.mode === "workshop" && !page.presenting && !page.simple
                         && (!page.lean || chain !== null)
                spacing: KanteStyle.unit(8)
                readonly property var chain: JSON.parse(ctl.chainJson)
                // Bars per block or phrases (cut at rests), as ctl.startChain takes them.
                readonly property var sizes: ["off", "2", "4", "phrases"]
                // Blocks running now; choosing them again keeps the step reached.
                property string size: "off"
                readonly property string order: chainBackward.checked ? "backward" : "forward"
                function start(size) {
                    chainRow.size = size
                    ctl.startChain(size, chainRow.order)
                }
                Row {
                    visible: !page.lean
                    spacing: KanteStyle.unit(8)
                    height: KanteStyle.heightMedium
                    KanteHud {
                        anchors.verticalCenter: parent.verticalCenter
                        fullText: texts.t("chain.title")
                        color: KanteStyle.mutedTextColor
                    }
                    KanteComboBox {
                        id: chainSize
                        anchors.verticalCenter: parent.verticalCenter
                        width: KanteStyle.unit(160)
                        Accessible.name: texts.t("chain.title")
                        model: [texts.t("chain.off"), texts.t("chain.two"), texts.t("chain.four"), texts.t("chain.phrases")]
                        onActivated: function(index) {
                            if (chainRow.sizes[index] === chainRow.size) {
                                return
                            }
                            chainRow.start(chainRow.sizes[index])
                        }
                    }
                    KanteSwitch {
                        id: chainBackward
                        anchors.verticalCenter: parent.verticalCenter
                        Accessible.name: texts.t("chain.backward")
                        onToggled: { if (chainRow.chain !== null) { chainRow.start(chainRow.sizes[chainSize.currentIndex]) } }
                    }
                    QQC2.Label { anchors.verticalCenter: parent.verticalCenter; text: texts.t("chain.backward"); color: KanteStyle.textColor }
                    KanteInfoTip {
                        anchors.verticalCenter: parent.verticalCenter
                        term: texts.t("chain.title")
                        info: texts.t("chain.hint")
                        accessibleName: texts.t("help.about", { term: texts.t("chain.title") })
                    }
                }
                QQC2.Label {
                    visible: chainRow.chain !== null
                    height: KanteStyle.heightMedium
                    verticalAlignment: Text.AlignVCenter
                    text: chainRow.chain !== null ? chainRow.chain.text : ""
                    color: KanteStyle.textColor
                }
                // Bars chosen by hand end the blocks: the list says so.
                Connections {
                    target: ctl
                    function onChainJsonChanged() {
                        if (JSON.parse(ctl.chainJson) === null) {
                            chainSize.currentIndex = 0
                            chainRow.size = "off"
                        }
                    }
                }
            }

            // Note density (LH-MOD-06): fewer notes while a part is new; per section, fixable. A Flow:
            // as one row its width pushed the whole page past a narrow window (QA 14.10., 700 px).
            Flow {
                id: densityRow
                Layout.fillWidth: true
                // Calls and answers have their own notes: no share of them (LH-LRN-19).
                visible: (ctl.mode === "song" || ctl.mode === "workshop") && !page.presenting && !page.simple && !page.lean && !ctl.call
                spacing: KanteStyle.unit(8)
                // In a run-through the part is the whole piece (QA 14.10.: "this section" without one).
                readonly property string fixedText: ctl.mode === "workshop" ? texts.t("density.fixed") : texts.t("density.fixed.piece")
                BetweenRuns {
                    KanteHud { anchors.verticalCenter: parent.verticalCenter; fullText: texts.t("density.title"); color: KanteStyle.mutedTextColor }
                    KanteSegmented {
                        Accessible.name: texts.t("density.title")
                        // Shares of 25 % each; the index is the share's step.
                        model: [25, 50, 75].map(p => texts.t("density.share", {percent: p})).concat([texts.t("density.full")])
                        tooltips: model.map(() => texts.t("density.hint"))
                        currentIndex: ctl.density / 25 - 1
                        onActivated: function(index) { ctl.changeDensity((index + 1) * 25, ctl.densityFixed ? "fixed" : "free") }
                    }
                }
                BetweenRuns {
                    KanteSwitch {
                        anchors.verticalCenter: parent.verticalCenter
                        checked: ctl.densityFixed
                        Accessible.name: densityRow.fixedText
                        onToggled: ctl.changeDensity(ctl.density, checked ? "fixed" : "free")
                    }
                    QQC2.Label { anchors.verticalCenter: parent.verticalCenter; text: densityRow.fixedText; color: KanteStyle.textColor }
                }
            }

            // Between runs only: Kontra suggests, the player decides (round 5).
            DensityHint {
                Layout.fillWidth: true
            }

            // Call and response (LH-LRN-19): needs chords and four bars.
            CallResponse {
                Layout.fillWidth: true
                possible: page.bars.length >= 4 && page.bars.some(function(b) { return b.chord })
                visible: !page.presenting && !page.lean && !ctl.probing
            }
        }

        // Blind probe running: why the notes are gone (P1 would think they broke).
        KanteCallout {
            Layout.fillWidth: true
            visible: ctl.probing
            kind: KanteCallout.Kind.Info
            autoHide: false
            title: texts.t("probe.banner", { from: workshopRow.fromBar, to: workshopRow.toBar })
            onVisibleChanged: { if (visible) { Accessible.announce(title) } }
        }

        // Wait mode: what to play next, in words (LH-MOD-03). An instruction, not a warning (QA
        // P1: the hazard banner read as an alarm); read out by screen readers when it changes (P7).
        KanteCallout {
            id: waitCallout
            Layout.fillWidth: true
            // The whole wait mode, not each held note: the notes stay put (owner 12.11.).
            visible: ctl.mode === "wait"
            kind: KanteCallout.Kind.Info
            autoHide: false
            title: ctl.holdingIndex >= 0 && ctl.holdingText !== "" ? ctl.holdingText : texts.t("mode.wait.hint")
        }
        Connections {
            target: ctl
            function onHoldingTextChanged() {
                if (ctl.holdingIndex >= 0 && ctl.holdingText !== "")
                    waitCallout.Accessible.announce(ctl.holdingText)
            }
        }

        NotesArea {
            id: notesArea
            Layout.fillWidth: true
            Layout.fillHeight: true
            Layout.minimumHeight: page.notesRoom
            Layout.preferredHeight: page.notesRoom
            KanteTabLane {
                id: lane
                anchors.fill: parent
                visible: ctl.view === "lane"
                strings: page.stringNames.length
                stringNames: page.stringNames
                lowStringOnTop: ctl.lowStringOnTop
                notes: page.shown
                marks: page.marks
                onNotesChanged: Qt.callLater(function() { page.catchUp(lane) })
                bars: page.times
                // Hidden views stand still (each moving view redraws every tick).
                position: visible ? ctl.position : 0
                // Wide enough that eighths at 160 BPM do not overlap: about two note heads per beat.
                pixelsPerSecond: Math.max(KanteStyle.unit(320), height * 1.6) * Math.max(0.5, ctl.speed)
                accessibleName: texts.t("lane.name")
                loopStart: ctl.loopStart
                loopEnd: ctl.loopEnd
            }
            TabStaff {
                id: tabStaff
                anchors.fill: parent
                presentScale: page.presentScale
                densestBar: page.densestBar
                noteWidth: page.tabNoteWidth
                room: page.barRoom
                visible: ctl.view === "tab"
                strings: page.stringNames.length
                stringNames: page.stringNames
                lowStringOnTop: ctl.lowStringOnTop
                notes: visible ? page.shown : []
                marks: page.marks
                onNotesChanged: Qt.callLater(function() { page.catchUp(tabStaff) })
                bars: page.bars
                position: visible ? ctl.position : 0
                loopStart: ctl.loopStart
                loopEnd: ctl.loopEnd
            }
            Loader {
                id: bassLoader
                anchors.fill: parent
                active: ctl.view === "notation"
                sourceComponent: NotationStaff {
                    id: bassStaff
                    objectName: "bassStaff"
                    anchors.fill: parent
                    presentScale: page.presentScale
                    densestBar: page.densestBar
                    signSpaces: page.barRoom.staffSpaces
                    visible: ctl.view === "notation"
                    notes: visible ? page.shownStaff : []
                    rests: page.staff.rests
                    keyFifths: page.staff.keyFifths
                    chords: page.staff.chords
                    marks: page.marks
                    onNotesChanged: Qt.callLater(function() { page.catchUp(bassStaff) })
                    bars: page.bars
                    position: visible ? ctl.position : 0
                    loopStart: ctl.loopStart
                    loopEnd: ctl.loopEnd
                }
            }
            // Notation above tablature (LH-ANZ-04).
            Loader {
                id: combinedLoader
                anchors.fill: parent
                active: ctl.view === "combined"
                sourceComponent: ColumnLayout {
                    id: combined
                    anchors.fill: parent
                    visible: ctl.view === "combined"
                    spacing: KanteStyle.unit(8)
                    readonly property var views: [combinedBass, combinedTab]
                    // Room a bar takes in the tablature before growing: per onset, and its fingers.
                    readonly property real barRoom: Math.max(page.densestBar * KanteStyle.unit(26),
                                                             page.barRoom.tabSpaces * KanteStyle.unit(14))
                    // Staff space that one line of the tablature leaves (not its height: that follows
                    // `staffFits`); below the smallest space the staff lay on it.
                    readonly property real tabLine: combinedTab.lineUnits * combinedTab.baseLs
                    readonly property bool parts: page.bars.some(function(b) { return b.section !== undefined && b.section !== "" })
                    readonly property real staffUnits: (combinedBass.hasChords ? 16.5 : 14.5) + (parts ? 0.5 : 0)
                    readonly property real room: height - spacing - (parts ? KanteStyle.unit(18) : 0)
                    readonly property real spaceLeft: (room - tabLine) / staffUnits
                    // Presenting, staff and tablature grow into the room, by one factor (QA Q2-20).
                    readonly property real grow: !page.presenting ? 1 : Math.max(page.presentScale, Math.min(2.4,
                        room / (staffUnits * KanteStyle.unit(10) + combinedTab.lineUnits * KanteStyle.unit(14)),
                        // Not past what the densest bar has of the width (clef and names: 200).
                        (width - KanteStyle.unit(200)) / Math.max(1, barRoom)))
                    readonly property bool staffFits: spaceLeft >= KanteStyle.unit(4)
                    KanteBassStaff {
                        id: combinedBass
                        objectName: "combinedBass"
                        visible: combined.staffFits
                        settleMs: applicationWindow().staffSettleMs
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        // Half the room is the staff's (G18); from the column, not its own height,
                        // which follows its size.
                        // In a low window the tablature keeps its height, the staff takes the rest (S12).
                        staffSpace: Math.min(KanteStyle.unit(10) * combined.grow, combined.spaceLeft,
                                             page.presenting ? combined.spaceLeft : combined.room / 2 / combined.staffUnits)
                        // The same bars as the tablature below, so each bar sits over its tab.
                        barsPerSystem: combinedTab.perSystem
                        alignTo: combinedTab
                        notes: combined.visible ? page.shownStaff : []
                        rests: page.staff.rests
                        keyFifths: page.staff.keyFifths
                        chords: page.staff.chords
                        marks: page.marks
                        onNotesChanged: Qt.callLater(function() { page.catchUp(combinedBass) })
                        bars: page.bars
                        position: combined.visible ? ctl.position : 0
                        loopStart: ctl.loopStart
                        loopEnd: ctl.loopEnd
                    }
                    KanteTabStaff {
                        id: combinedTab
                        objectName: "combinedTab"
                        alignTo: combinedBass
                        settleMs: applicationWindow().staffSettleMs
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        // Alone it takes the room there is, however low, with all its strings.
                        fill: !combined.staffFits
                        Layout.minimumHeight: fill ? 0 : implicitHeight
                        lineSpacing: KanteStyle.unit(14) * combined.grow
                        // A low window keeps the level below (S12): the staff above shows the rhythm.
                        rhythm: !page.compact
                        // The room per note grows with the lines, or fret numbers run together. The
                        // staff above shares the bars, so its signs count too.
                        minBarWidth: Math.max(KanteStyle.unit(200), combined.barRoom * combined.grow,
                                              page.barRoom.staffSpaces * combinedBass.staffSpace)
                        maxGrow: page.barRoom.growth(combinedTab)
                        strings: page.stringNames.length
                        stringNames: page.stringNames
                        lowStringOnTop: ctl.lowStringOnTop
                        notes: combined.visible ? page.shown : []
                        marks: page.marks
                        onNotesChanged: Qt.callLater(function() { page.catchUp(combinedTab) })
                        bars: page.bars
                        position: combined.visible ? ctl.position : 0
                        loopStart: ctl.loopStart
                        loopEnd: ctl.loopEnd
                    }
                }
            }
            // Bass over MIDI (J-E1, P5): the notes fall onto the keys to play.
            Loader {
                id: keysLoader
                anchors.fill: parent
                active: ctl.view === "keys"
                sourceComponent: ColumnLayout {
                    id: keysView
                    anchors.fill: parent
                    visible: ctl.view === "keys"
                    spacing: 0
                    readonly property var views: [keyLane]
                    KanteKeyLane {
                        id: keyLane
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        low: page.keys.low
                        high: page.keys.high
                        noteNames: page.keys.names
                        notes: keysView.visible ? page.shown : []
                        marks: page.marks
                        onNotesChanged: Qt.callLater(function() { page.catchUp(keyLane) })
                        bars: page.bars
                        position: keysView.visible ? ctl.position : 0
                        pixelsPerSecond: Math.max(KanteStyle.unit(240), height * 1.2) * Math.max(0.5, ctl.speed)
                        accessibleName: texts.t("keyboard.lane")
                        loopStart: ctl.loopStart
                        loopEnd: ctl.loopEnd
                    }
                    KanteKeyboard {
                        Layout.fillWidth: true
                        // Lower in a low window, so the falling notes keep room above the level (S12).
                        Layout.preferredHeight: KanteStyle.unit(page.compact ? 50 : 90)
                        low: page.keys.low
                        high: page.keys.high
                        noteNames: page.keys.names
                        markers: page.nextNote ? [{ midi: page.nextNote.midi, role: "next" }] : []
                        accessibleName: texts.t("keyboard.name")
                        roleNames: ({ current: texts.t("keyboard.current"), next: texts.t("keyboard.next"),
                                      root: texts.t("keyboard.root"), scale: texts.t("keyboard.scale") })
                        markerText: texts.t("keyboard.marker")
                    }
                }
            }
            CountInBeat {}
        }

        PracticeFooter {
            objectName: "footer"
            Layout.fillWidth: true
            Layout.minimumHeight: implicitHeight
            practice: page
        }

        RowLayout {
            id: transportRow
            Layout.fillWidth: true
            Layout.minimumHeight: implicitHeight
            spacing: KanteStyle.unit(8)
            KanteTransportBar {
                id: transport
                objectName: "transport"
                locale: Qt.locale(texts.t("app.locale"))
                Layout.fillWidth: true
                playing: ctl.playing
                looping: ctl.loopStart >= 0
                metronome: ctl.metronome
                countIn: ctl.countIn
                speed: ctl.speed
                rewindText: texts.t("transport.rewind")
                playText: texts.t("transport.play")
                pauseText: texts.t("transport.pause")
                loopText: texts.t("transport.loop")
                speedText: texts.t("transport.speed")
                metronomeText: texts.t("transport.metronome")
                countInText: texts.t("transport.countin")
                positionName: texts.t("transport.position")
                accessibleName: texts.t("transport.name")
                onCountInToggled: ctl.changeCountIn(!ctl.countIn)
                minSpeed: 0.25
                maxSpeed: 1.5
                position: ctl.position / ctl.speed  // Seconds as they pass at this tempo (QA Q1-10).
                duration: ctl.duration / ctl.speed
                onPlayToggled: ctl.togglePlay()
                onRewind: ctl.rewind()
                onSpeedChangeRequested: function(speed) { ctl.changeSpeed(speed) }
                onMetronomeToggled: ctl.changeOptions(!ctl.metronome, ctl.reference, ctl.lowStringOnTop)
                onLoopToggled: {
                    if (ctl.loopStart >= 0) {
                        ctl.clearLoop()
                        return
                    }
                    var bar = page.barAt(ctl.position)
                    ctl.loopBars(bar, Math.min(bar + 1, page.bars.length - 1))
                }
            }
        }
    }

    MixerLayer {
        id: mixerLayer
        column: pageContent; startRow: notesArea; stopRow: transportRow
        open: mixerButton.checked && !page.presenting
    }

    // Made when first asked for: not seen on opening (a click on "Practice" waited for them).
    function openAlign() { alignLoader.active = true; alignLoader.item.open() }
    function openBacking() {
        backingLoader.active = true
        backingLoader.item.currentFolder = backingFolder()
        backingLoader.item.open()
    }
    // Where the loaded piece lies (the library's newest entry), else Music, where recordings
    // usually are (QA Q2-19; 14.10.: the working folder). Kontra's own files lie out of the way.
    function backingFolder() {
        const newest = JSON.parse(ctl.recentJson).sort((a, b) => b.lastUnix - a.lastUnix)[0]
        return (newest ? ctl.folderUrl(newest.path) : "")
            || StandardPaths.writableLocation(StandardPaths.MusicLocation)
    }
    Loader {
        id: alignLoader; active: false
        anchors.centerIn: parent
        sourceComponent: BackingAlign { width: Math.min(page.width - KanteStyle.unit(40), KanteStyle.unit(640)) }
        Component.onCompleted: if (ctl.showAlign) page.openAlign()
    }
    Loader {
        id: backingLoader; active: false
        objectName: "backingLoader"
        sourceComponent: FileDialog {
            // QA: Qt's dialog in the window, never the desktop portal.
            options: ctl.qaRun ? FileDialog.DontUseNativeDialog : 0
            title: texts.t("dialog.backing")
            nameFilters: [texts.t("backing.filter") + " (*.wav *.flac *.ogg *.mp3)"]
            onAccepted: ctl.chooseBacking(selectedFile.toString())
        }
    }

    SummaryLayer {
        id: summary
        anchors.fill: parent
        bleed: page.padding
        returnTo: transport
        behind: [pageContent, mixerLayer]
    }
}
