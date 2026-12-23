import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// One lesson (LH-LRN-07, J-G1), page by page: each page one step that fits a screen, the steps
// on top. A page shown counts as seen; the last one finishes the lesson. Terms open the glossary
// as a layer, so "back" returns to the same step.
Kirigami.ScrollablePage {
    id: page

    // Tab never leaves the focus below the edge (Kante 1.49, QA 27.10. S2).
    readonly property KanteFocusFollow focusFollow: KanteFocusFollow { flickable: page.flickable }

    readonly property var ctl: applicationWindow().ctl
    readonly property var texts: applicationWindow().texts
    readonly property string lessonId: applicationWindow().lessonId
    readonly property var lesson: {
        // Read again when a live course folder changes (LH-LRN-21).
        const folder = ctl.courseFolderJson
        const text = ctl.lessonJson(lessonId)
        return text !== "" ? JSON.parse(text) : null
    }
    readonly property int count: lesson ? lesson.pages.length : 0
    readonly property bool last: step >= count - 1
    property int step: Math.min(applicationWindow().lessonPage, Math.max(0, count - 1))
    property int earBlock: -1
    // Questions without an answer: they keep the lesson from being ticked off (QA Q1-03).
    property var open: lesson ? lesson.open : []

    onLessonChanged: open = lesson ? lesson.open : []

    function answered(block) {
        open = open.filter(function(q) { return q.page !== step || q.block !== block })
    }

    // The task at hand stays in view; a solved one shows the next below it, which "done" had
    // pushed over the edge (QA Q1-07).
    readonly property Item task: {
        if (earBlock < 0 || earBlock >= blocks.count) {
            return null
        }
        const running = blocks.itemAt(earBlock)
        if (running === null || running.round === null || !running.round.solved) {
            return running
        }
        // A text may stand between two tasks.
        for (let i = earBlock + 1; i < blocks.count; i++) {
            if (blocks.itemAt(i).kindName === "try") {
                return blocks.itemAt(i)
            }
        }
        return running
    }
    // Follows the layout: the answer makes the block above grow a frame later.
    readonly property real taskEnd: task ? task.y + task.height : 0
    onTaskEndChanged: {
        if (task) {
            const end = task.mapToItem(flickable.contentItem, 0, task.height).y
            flickable.contentY = Math.max(flickable.contentY, end - flickable.height)
        }
    }

    // A long step scrolls first; at its end the key turns to the next one (QA Q1-07).
    function pageDown() {
        if (flickable.atYEnd) {
            go(step + 1)
            return
        }
        const end = flickable.originY + flickable.contentHeight + flickable.bottomMargin - flickable.height
        flickable.contentY = Math.min(end, flickable.contentY + flickable.height * scrollShare)
    }
    function pageUp() {
        if (flickable.atYBeginning) {
            go(step - 1)
            return
        }
        const start = flickable.originY - flickable.topMargin
        flickable.contentY = Math.max(start, flickable.contentY - flickable.height * scrollShare)
    }
    // Part of the view a page key moves; the rest stays as a bearing.
    readonly property real scrollShare: 0.9

    function go(to) {
        if (earBlock >= 0) {
            ctl.earStop()
            earBlock = -1
        }
        step = to
        page.flickable.contentY = 0
    }

    background: Rectangle { color: KanteStyle.backgroundColor }
    title: lesson ? lesson.title : texts.t("learn.title")
    padding: KanteStyle.unit(16)
    leftPadding: applicationWindow().readingPad(width)
    rightPadding: leftPadding

    onStepChanged: {
        applicationWindow().lessonPage = step
        if (lesson) {
            ctl.lessonSeen(lessonId, step)
        }
    }
    Component.onCompleted: if (lesson) ctl.lessonSeen(lessonId, step)
    Component.onDestruction: if (earBlock >= 0) ctl.earStop()
    // A glossary layer shares the ear; once it stops it, the block here starts over.
    Connections {
        target: page.ctl
        function onEarStateChanged() {
            if (page.ctl.earState === "") {
                page.earBlock = -1
            }
        }
    }

    Shortcut { sequence: StandardKey.MoveToNextPage; enabled: !page.last || !page.flickable.atYEnd; onActivated: page.pageDown() }
    Shortcut { sequence: StandardKey.MoveToPreviousPage; enabled: page.step > 0 || !page.flickable.atYBeginning; onActivated: page.pageUp() }

    // Under the page, not after its text: "Next" stays where it was pressed, however long a step
    // is (owner 22.12.).
    footer: Rectangle {
        visible: page.count > 0
        color: KanteStyle.backgroundColor
        implicitHeight: steps.implicitHeight + 2 * KanteStyle.unit(12)
        RowLayout {
            id: steps
            objectName: "lessonSteps"
            x: page.leftPadding
            y: KanteStyle.unit(12)
            width: parent.width - page.leftPadding - page.rightPadding
            spacing: KanteStyle.unit(8)
            // Keeps its place on the first step, so "Next" does not move there either.
            KanteButton {
                opacity: page.step > 0 ? 1 : 0
                enabled: page.step > 0
                text: texts.t("learn.previous")
                onClicked: page.go(page.step - 1)
            }
            Item { Layout.fillWidth: true }
            KanteButton {
                readonly property bool leavesOpen: page.last && page.open.length > 0
                text: texts.t(leavesOpen ? "learn.finish.open" : page.last ? "learn.finish" : "learn.next")
                emphasis: leavesOpen ? KanteButton.Emphasis.Normal : KanteButton.Emphasis.Primary
                onClicked: page.last ? applicationWindow().show("learn") : page.go(page.step + 1)
            }
        }
    }

    ColumnLayout {
        id: content
        spacing: KanteStyle.unit(16)

        KanteButton {
            text: texts.t("learn.course")
            emphasis: KanteButton.Emphasis.Quiet
            onClicked: applicationWindow().show("learn")
        }
        KanteHeading { text: page.title; pageTitle: true }
        CourseFolderStatus { Layout.fillWidth: true }

        KanteCallout {
            Layout.fillWidth: true
            visible: page.lesson === null
            kind: KanteCallout.Kind.Warn
            autoHide: false
            title: texts.t("learn.missing")
        }
        // Not for this instrument (LH-LRN-12): said, not hidden.
        KanteCallout {
            Layout.fillWidth: true
            visible: page.lesson !== null && !page.lesson.fits
            kind: KanteCallout.Kind.Info
            autoHide: false
            title: texts.t("learn.locked")
        }

        KanteSteps {
            Layout.fillWidth: true
            visible: page.count > 1
            model: page.lesson ? page.lesson.pages.map(function(p) { return p.title }) : []
            current: page.step
            skipped: page.open.map(function(q) { return q.page })
            stepText: texts.t("learn.step")
            stateNames: ({ done: texts.t("learn.state.done"), current: texts.t("learn.state.current"),
                           upcoming: texts.t("learn.state.open"), skipped: texts.t("learn.state.skipped") })
        }

        // The steps above name the current page; a heading repeated it (QA 27.10.).
        KanteHeading {
            level: 2
            visible: page.count === 1
            text: page.lesson && page.count > 0 ? page.lesson.pages[page.step].title : ""
        }

        Repeater {
            id: blocks
            model: page.lesson && page.count > 0 ? page.lesson.pages[page.step].blocks : []
            delegate: LessonBlock {
                Layout.fillWidth: true
                lessonId: page.lessonId
                pageIndex: page.step
                earBlock: page.earBlock
                onTerm: function(id) { applicationWindow().glossary(id) }
                onEar: function(index) {
                    // A "listen" that fails (no device) leaves the running round as it was.
                    const before = page.earBlock
                    page.earBlock = index
                    if (!ctl.lessonEar(page.lessonId, page.step, index)) {
                        page.earBlock = before
                    }
                }
                onAnswered: page.answered(index)
                onTuner: applicationWindow().show("tuner")
            }
        }
    }
}
