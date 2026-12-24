import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante
import io.github.shrippen.kontra

Kirigami.ApplicationWindow {
    id: root

    title: texts.t("app.name") + (ctl.loaded ? " – " + ctl.title : "")
    width: Kirigami.Units.gridUnit * 72
    height: Kirigami.Units.gridUnit * 44
    minimumWidth: Kirigami.Units.gridUnit * 26
    minimumHeight: Kirigami.Units.gridUnit * 22

    // Every page has its own heading; Kirigami's title bar above it was empty or said the same
    // again and took 45 px (QA 14.10., a beamer at 150 % has 480).
    pageStack.globalToolBar.style: Kirigami.ApplicationHeaderStyle.None

    property alias ctl: ctl
    property alias texts: texts
    property string current: ""
    // Presentation mode of the practice page (LH-ANZ-09): full screen, no sidebar.
    property bool presenting: false
    property int visibilityBefore: Window.Windowed
    property bool drawerBefore: false
    // Narrow windows take the sidebar as an overlay, closed; wide ones show it. Following the
    // width both ways: closing once at start hid it for good when the window became wide only
    // after loading (QA 14.10.).
    onWideScreenChanged: wideScreen ? globalDrawer.open() : globalDrawer.close()

    readonly property real drawerEdge: globalDrawer && !globalDrawer.modal
        ? globalDrawer.width * globalDrawer.position : 0
    SidebarInset {
        id: sidebarInset
        edge: root.drawerEdge
        drawer: root.globalDrawer
    }
    // Page and sidebar show together once the sidebar has its place.
    contentItem.opacity: sidebarInset.ready ? 1 : 0
    Binding {
        target: root.globalDrawer
        property: "opacity"
        value: root.contentItem.opacity
    }
    Behavior on contentItem.opacity {
        NumberAnimation { duration: KanteStyle.duration }
    }
    contentItem.anchors.leftMargin: sidebarInset.margin
    contentItem.transform: Translate { x: sidebarInset.offset }

    // Tab and notation lay out again only this long after the window stopped changing size
    // (polish pass, 12.11.): a drag no longer rebuilds the notes on every step. 120 ms felt slow
    // (owner 12.11.). Other changes of their room (a mode's rows, a callout) lay out at once,
    // while the notes glide (NotesArea).
    readonly property int staffSettleMs: resizing ? 60 : 0
    // True from a size change of the window until it rests; Qt changes the window's size before
    // its content's, so the notes already see it.
    property bool resizing: false
    onWidthChanged: noteResize()
    onHeightChanged: noteResize()
    function noteResize() {
        resizing = true
        resizeRest.restart()
    }
    Timer {
        id: resizeRest
        interval: 250
        onTriggered: root.resizing = false
    }

    // Every page keeps one reading width, centred; only the practice page (notes) stays full width.
    readonly property int readingWidth: KanteStyle.unit(1040)
    function readingPad(pageWidth) {
        return Math.max(KanteStyle.unit(16), (pageWidth - readingWidth) / 2)
    }

    onPresentingChanged: {
        // Room, scale and window size change within a moment: the staffs lay out once.
        noteResize()
        if (presenting) {
            drawerBefore = globalDrawer.drawerOpen
            globalDrawer.close()
            visibilityBefore = visibility
            showFullScreen()
            return
        }
        visibility = visibilityBefore === Window.FullScreen ? Window.Windowed : visibilityBefore
        // The sidebar comes back as it was before (QA 27.10., P4: gone after Esc); a window that
        // turns narrow later closes it again (onWideScreenChanged).
        if (drawerBefore) {
            globalDrawer.open()
        }
    }
    readonly property var pages: ({
        home: Qt.resolvedUrl("StartPage.qml"),
        setup: Qt.resolvedUrl("SetupPage.qml"),
        progress: Qt.resolvedUrl("ProgressPage.qml"),
        exercises: Qt.resolvedUrl("ExercisePage.qml"),
        quiz: Qt.resolvedUrl("QuizPage.qml"),
        ear: Qt.resolvedUrl("EarPage.qml"),
        learn: Qt.resolvedUrl("LearnPage.qml"),
        lesson: Qt.resolvedUrl("LessonPage.qml"),
        review: Qt.resolvedUrl("ReviewPage.qml"),
        library: Qt.resolvedUrl("LibraryPage.qml"),
        practice: Qt.resolvedUrl("PracticePage.qml"),
        tuner: Qt.resolvedUrl("TunerPage.qml"),
        settings: Qt.resolvedUrl("SettingsPage.qml")
    })

    Controller { id: ctl }
    Texts { id: texts; source: ctl.texts }

    // Kante is the default style; Kante Light and System (Breeze) are opt-in (settings).
    Binding {
        target: KanteStyle
        property: "kind"
        value: ctl.style === "kante-light" ? KanteStyle.Kind.KanteLight
             : ctl.style === "system" ? KanteStyle.Kind.System : KanteStyle.Kind.Kante
    }
    // Kante is dark, Kante Light is light (like lmix); System follows the platform.
    Binding {
        target: KanteStyle
        property: "preferDark"
        value: ctl.style === "kante"
    }
    Binding {
        target: KanteStyle
        property: "noteStateNames"
        value: ({
            pending: "",
            hit: texts.t("result.hit"),
            wrong: texts.t("result.wrong"),
            offpitch: texts.t("result.offpitch"),
            missed: texts.t("result.missed"),
            early: texts.t("result.early"),
            late: texts.t("result.late")
        })
    }
    // Technique signs (LH-BEW-06, Kante 1.31): names for screen readers and legends.
    Binding {
        target: KanteStyle
        property: "techniqueNames"
        value: ({
            slide: texts.t("technique.slide"),
            hammer: texts.t("technique.hammer"),
            pull: texts.t("technique.pull"),
            slap: texts.t("technique.slap"),
            pop: texts.t("technique.pop"),
            ghost: texts.t("technique.ghost"),
            dead: texts.t("technique.dead")
        })
    }
    Binding {
        target: KanteStyle
        property: "techniqueResultNames"
        value: ({
            played: texts.t("technique.result.played"),
            other: texts.t("technique.result.other"),
            unheard: texts.t("technique.result.unheard")
        })
    }
    // Rehearsal marks for screen readers (Kante 1.50): "Teil Refrain · B".
    Binding { target: KanteStyle; property: "partText"; value: texts.t("lane.part") }
    // String colours (LH-ANZ-06): Kante's palettes ("kante", "mono", "bright"); lane, staff and
    // fretboard take them from KanteStyle (Kante 1.28). States keep their own colours and shapes.
    Binding { target: KanteStyle; property: "stringPalette"; value: ctl.stringColors }
    // Round 6: follow the desktop (animations off there means durations 0), or the own switch.
    readonly property bool systemReducesMotion: Kirigami.Units.longDuration === 0
    Binding { target: KanteStyle; property: "motion"; value: ctl.motion !== "reduce" }
    KanteScope { target: root.contentItem }
    // Its labels take the highlighted text colour from Kirigami's theme; its ground and disabled
    // entries Kante's too (Kante 1.51; QA 28.10., P1 on a light system: white, 1.4:1).
    KanteScope {
        target: root.globalDrawer ? root.globalDrawer.contentItem : null
        popup: root.globalDrawer
    }
    color: KanteStyle.themed ? KanteStyle.backgroundColor : Kirigami.Theme.backgroundColor

    // The lesson open on the lesson page and its step, kept while the tuner or an exercise runs.
    property string lessonId: ""
    property int lessonPage: 0
    // The exercise level to open first (setup "Ich spiele schon": the basics); -1 = the plan's.
    property int exerciseLevel: -1
    // The chapter "Kann ich schon" checks on the review page ("" = the questions due).
    property string checkChapter: ""

    // A glossary entry ("" the index) as a layer over the page that asked (J-G2).
    GlossaryReturn { id: glossaryReturn; pageStack: root.pageStack }
    function glossary(id) {
        glossaryReturn.save()
        var layer = pageStack.layers.push(Qt.resolvedUrl("GlossaryPage.qml"), { termId: id })
        nameFocus.createObject(layer, { page: layer })
    }

    // Names the area a page switch leaves the focus on (QA 28.10., B8).
    Component { id: nameFocus; PageFocusName {} }

    // For the start page and the daily practice.
    property alias opener: opener
    property alias daily: daily

    PieceOpener {
        id: opener
        ctl: root.ctl
        current: root.current
        onShowRequested: name => root.show(name)
    }
    function openPiece(path, prepare, after) { return opener.openPiece(path, prepare, after) }
    function openNext() { opener.openNext() }

    DailyRound {
        id: daily
        ctl: root.ctl
        opener: opener
        onShowRequested: name => root.show(name)
        onLessonRequested: id => {
            root.lessonId = id
            root.lessonPage = 0
            root.show("lesson")
        }
    }

    // `section`: a settings section to scroll to (SettingsPage.showSection).
    function show(name, section) {
        if ((current === "tuner" || current === "setup" || current === "quiz") && name !== current) {
            ctl.stopTuner()
        }
        // Kirigami creates pages from a URL without a visual parent, and Qt 6.12 warns ("not
        // placed in the graphics scene"); a page created here has one. Pages pushed as objects
        // are not destroyed by the page row, so the old one is.
        var old = pageStack.currentItem
        pageIn.stop()
        var component = Qt.createComponent(pages[name])
        if (component.status !== Component.Ready) {
            console.warn(component.errorString())
            return
        }
        glossaryReturn.forget()
        while (pageStack.layers.depth > 1) {
            pageStack.layers.pop()
        }
        // Only now: on a load error the drawer kept marking a page that never showed.
        current = name
        var page = component.createObject(pageStack)
        nameFocus.createObject(page, { page: page })
        if (section && page.showSection) {
            page.showSection(section)
        }
        if (pageStack.depth === 0) {
            pageStack.push(page)
        } else {
            pageStack.replace(page)
            if (KanteStyle.animate) {
                pageIn.play(page)
            }
        }
        if (old) {
            old.destroy()
        }
    }

    // A page fades in from 8 px below; the old one is already gone.
    Translate { id: lift }
    ParallelAnimation {
        id: pageIn
        property Item page: null
        function play(item) {
            stop()
            if (page) {
                page.transform = []
            }
            page = item
            item.opacity = 0
            lift.y = pageInOffset
            item.transform = [lift]
            restart()
        }
        onFinished: {
            if (!page) {
                return
            }
            page.transform = []
            page.opacity = 1
            page = null
        }
        NumberAnimation { target: pageIn.page; property: "opacity"; to: 1; duration: KanteStyle.durationFast }
        NumberAnimation { target: lift; property: "y"; to: 0; duration: KanteStyle.durationFast; easing.type: Easing.OutCubic }
    }
    readonly property int pageInOffset: 8

    // Development (KONTRA_LIVE_QML, live_qml.cpp): an edited file shows without a restart. The
    // page goes first, so its components leave the engine's cache; then it is built from disk.
    // Main.qml itself and what it holds directly need a restart.
    function unloadPage() {
        var old = pageStack.currentItem
        pageStack.clear()
        if (old) {
            old.destroy()
        }
    }
    function reloadPage() {
        show(current)
    }

    globalDrawer: Kirigami.GlobalDrawer {
        // In the presentation the sidebar leaves: "visible: false" alone kept its room and
        // showed it (QA 14.10., P4 at the beamer). Modal and closed, it takes none.
        isMenu: false
        modal: !root.wideScreen || root.presenting
        // Its handle lay over the transport's time in the presentation.
        handleVisible: !root.presenting && modal
        collapsed: !root.wideScreen
        // Grouped by what the player does: start; play pieces; learn; look back; tools. Setup lives
        // in the settings and on the start page.
        actions: [
            Kirigami.Action { text: texts.t("nav.home"); icon.name: "go-home"; checked: root.current === "home"; shortcut: "Ctrl+1"; onTriggered: root.show("home") },
            NavSeparator {},
            Kirigami.Action { text: texts.t("nav.library"); icon.name: "folder-music"; checked: root.current === "library"; shortcut: "Ctrl+2"; onTriggered: root.show("library") },
            Kirigami.Action { text: texts.t("nav.practice"); icon.name: "media-playback-start"; enabled: ctl.loaded; checked: root.current === "practice"; shortcut: "Ctrl+3"; onTriggered: root.show("practice") },
            Kirigami.Action { text: texts.t("nav.exercises"); icon.name: "view-media-playlist"; checked: root.current === "exercises"; shortcut: "Ctrl+4"; onTriggered: root.show("exercises") },
            NavSeparator {},
            Kirigami.Action { text: texts.t("nav.learn"); icon.name: "applications-education"; checked: root.current === "learn" || root.current === "lesson" || root.current === "review"; shortcut: "Ctrl+5"; onTriggered: root.show("learn") },
            Kirigami.Action { text: texts.t("nav.quiz"); icon.name: "games-config-board"; checked: root.current === "quiz"; shortcut: "Ctrl+6"; onTriggered: root.show("quiz") },
            Kirigami.Action { text: texts.t("nav.ear"); icon.name: "audio-headphones"; checked: root.current === "ear"; shortcut: "Ctrl+7"; onTriggered: root.show("ear") },
            NavSeparator {},
            Kirigami.Action { text: texts.t("nav.progress"); icon.name: "view-statistics"; checked: root.current === "progress"; shortcut: "Ctrl+8"; onTriggered: root.show("progress") },
            NavSeparator {},
            Kirigami.Action { text: texts.t("nav.tuner"); icon.name: "audio-input-line"; checked: root.current === "tuner"; shortcut: "Ctrl+9"; onTriggered: root.show("tuner") },
            Kirigami.Action { text: texts.t("nav.settings"); icon.name: "settings-configure"; checked: root.current === "settings" || root.current === "setup"; shortcut: "Ctrl+0"; onTriggered: root.show("settings") }
        ]
        // Hear the bass through Kontra, from every page (LH-EIN-18): the same switch as in the
        // mixer. Collapsed, the switch alone; its name stays for screen readers and the tooltip.
        footer: KanteSwitch {
            id: hearBass
            // A built-in jack has no interface whose direct monitor would double the bass.
            readonly property string hint: texts.t(ctl.laptopJack ? "nav.monitor.hint.jack" : "nav.monitor.hint")
            leftPadding: KanteStyle.unit(12)
            bottomPadding: KanteStyle.unit(12)
            text: root.globalDrawer.collapsed ? "" : texts.t("nav.monitor")
            checked: ctl.monitor
            focusPolicy: Qt.StrongFocus
            Accessible.name: texts.t("nav.monitor")
            Accessible.description: hint
            QQC2.ToolTip.visible: hovered
            QQC2.ToolTip.text: hint
            onToggled: ctl.changeMonitor(checked)
        }
    }

    DrawerFocus { drawer: root.globalDrawer }
    CollapseBack { drawer: root.globalDrawer }
    readonly property SidebarPalette sidebarPalette: SidebarPalette { drawer: root.globalDrawer }

    // Audio and session are polled here, ~60 times a second.
    Timer {
        interval: 16
        running: true
        repeat: true
        onTriggered: ctl.tick()
    }

    // The daily practice's line and notes for the user sit in bars under the page, not over it:
    // the page gets shorter, nothing is hidden or clickable behind a note (QA 14.10.: the latency
    // note covered the transport bar and was see-through).
    // In the content area beside the sidebar (a window footer started under the sidebar); the
    // page stack ends above it.
    Binding {
        target: root.pageStack
        property: "anchors.bottomMargin"
        value: (noteBar.visible ? noteBar.height : 0) + (dailyBar.visible ? dailyBar.height : 0)
    }
    // Above the notes; the presentation shows the piece only.
    DailyBar {
        id: dailyBar
        parent: root.pageStack.parent
        anchors { left: root.pageStack.left; right: root.pageStack.right; bottom: parent.bottom }
        anchors.bottomMargin: noteBar.visible ? noteBar.height : 0
        z: 10
        daily: root.presenting ? null : daily
        texts: texts
    }
    NoteBar {
        id: noteBar
        parent: root.pageStack.parent
        anchors { left: root.pageStack.left; right: root.pageStack.right; bottom: parent.bottom }
        z: 10
        ctl: root.ctl
        texts: texts
        place: root.current + "\n" + (ctl.loaded ? ctl.title : "")
    }

    // QA (P7): --focus-log writes each keyboard focus change, to find stops nobody can see.
    onActiveFocusItemChanged: {
        if (Qt.application.arguments.indexOf("--focus-log") < 0 || !activeFocusItem)
            return
        var it = activeFocusItem
        var r = it.mapToItem(null, 0, 0)
        console.warn("focus", it, it.Accessible.name || it.text || "", Math.round(r.x), Math.round(r.y),
                    Math.round(it.width), Math.round(it.height), it.visible)
    }

    // QA and release screenshots: --screenshot PATH [--screenshot-after MS].
    Timer {
        interval: Math.max(100, ctl.screenshotAfter)
        running: ctl.screenshotPath !== ""
        onTriggered: {
            // --screenshot-notes: the note bar under the page instead (QA; the window itself cannot
            // be grabbed).
            var notes = Qt.application.arguments.indexOf("--screenshot-notes") >= 0
            var item = notes ? noteBar : (root.pageStack.currentItem || root.contentItem)
            item.grabToImage(function(result) {
                result.saveToFile(ctl.screenshotPath)
                if (ctl.quitAfter <= 0) {
                    Qt.quit()
                }
            })
        }
    }
    Timer {
        interval: Math.max(100, ctl.quitAfter)
        running: ctl.quitAfter > 0
        onTriggered: Qt.quit()
    }

    // Space starts and stops everywhere except in text fields and on a button reached by keyboard,
    // which Space presses (LH-MOD-07; QA 27.10., P7: Space on "practise bar 7 in the workshop" in
    // the summary started a run instead). A clicked button keeps focus but not visual focus.
    readonly property bool spaceFree: {
        var item = activeFocusItem
        return !(item && ((item instanceof QQC2.AbstractButton && item.visualFocus) || item.hasOwnProperty("cursorPosition")))
    }
    Shortcut {
        sequence: "Space"
        enabled: ctl.loaded && root.current === "practice" && root.spaceFree
        onActivated: ctl.togglePlay()
    }

    // "?" shows the shortcuts over any page, not while a text is typed.
    Shortcut {
        sequence: "?"
        enabled: !(root.activeFocusItem && root.activeFocusItem.hasOwnProperty("cursorPosition"))
        onActivated: root.showKeys()
    }
    // Built when first asked for: a page change must not wait for it.
    Loader { id: keys; active: false; sourceComponent: KeysDialog { texts: root.texts } }
    function showKeys() {
        keys.active = true
        keys.item.open()
    }

    Component.onCompleted: {
        // No --page: the assistant on first start, else practice for an opened file or the start page.
        var first = ctl.startPage
        if (first === "") {
            first = !ctl.setupDone && !ctl.loaded ? "setup" : (ctl.loaded ? "practice" : "home")
        }
        // First start with animations off on the desktop: the page-wise tab, not the lane.
        if (!ctl.setupDone && ctl.motion === "system" && systemReducesMotion && ctl.view === "lane")
            ctl.changeView("tab")
        show(first)
        if (ctl.startLoop !== "" && ctl.loaded) {
            var bars = ctl.startLoop.split("-")
            ctl.loopBars(Number(bars[0]) - 1, Number(bars[1]) - 1)
        }
        if (ctl.autoprobe && ctl.loaded) {
            ctl.startProbe()
        } else if (ctl.autoplay && ctl.loaded) {
            ctl.togglePlay()
        }
        if (ctl.autocalibrate) {
            ctl.startCalibration()
        }
    }
}
