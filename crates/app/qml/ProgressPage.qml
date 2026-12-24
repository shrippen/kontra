import QtQuick
import QtCore
import QtQuick.Layouts
import QtQuick.Dialogs
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// Progress (LH-FOR-01, journey J-C1): practice time per day and what each piece has reached.
// Encouraging, no ranking: it compares the player only with themselves.
Kirigami.ScrollablePage {
    id: page

    // Tab never leaves the focus below the edge (Kante 1.49, QA 27.10. S2).
    readonly property KanteFocusFollow focusFollow: KanteFocusFollow { flickable: page.flickable }

    readonly property var ctl: applicationWindow().ctl
    readonly property var texts: applicationWindow().texts
    property var summary: ({ pieces: [], runs: [], lessons: [] })
    readonly property int dayCount: 14
    // LH-FOR-04: the piece whose report is being saved.
    property string reportSongId: ""

    // Minutes per local day, oldest first, the last entry is today.
    readonly property var days: {
        var out = []
        var today = new Date()
        today.setHours(0, 0, 0, 0)
        for (var i = dayCount - 1; i >= 0; i--) {
            var start = new Date(today.getTime())
            start.setDate(today.getDate() - i)
            out.push({ start: start.getTime(), minutes: 0 })
        }
        for (var r = 0; r < summary.runs.length; r++) {
            var t = summary.runs[r].unix * 1000
            for (var d = out.length - 1; d >= 0; d--) {
                if (t >= out[d].start) {
                    if (d === out.length - 1 || t < out[d + 1].start) out[d].minutes += summary.runs[r].s / 60
                    break
                }
            }
        }
        return out
    }
    readonly property var lastWeek: days.slice(dayCount - 7)
    // Unrounded: a first run of 20 s is practice too (QA 13.10.: "not practised this week").
    readonly property real weekTime: lastWeek.reduce(function(s, d) { return s + d.minutes }, 0)
    // Under a minute says so, like the pieces below (QA 14.10.: "1 min" above, "under 1 min" below).
    readonly property string weekTimeText: weekTime < 1 ? texts.t("progress.underminute")
                                                        : texts.t("progress.minutes", { minutes: Math.round(weekTime) })
    readonly property int weekDays: lastWeek.filter(function(d) { return d.minutes > 0 }).length
    readonly property string weekText: texts.t(weekDays === 1 ? "progress.week.oneday" : "progress.week",
                                               { time: weekTimeText, days: weekDays })

    function reload() { summary = JSON.parse(ctl.progressJson()) }
    function dateText(unix) {
        var date = new Date(unix * 1000)
        return date.getDate() + "." + (date.getMonth() + 1) + "."
    }

    background: Rectangle { color: KanteStyle.backgroundColor }
    title: texts.t("progress.title")
    padding: KanteStyle.unit(16)
    leftPadding: applicationWindow().readingPad(width)
    rightPadding: leftPadding

    Component.onCompleted: reload()

    ColumnLayout {
        spacing: KanteStyle.unit(16)

        KanteHeading { text: texts.t("progress.title"); pageTitle: true }

        KanteEmptyState {
            Layout.fillWidth: true
            visible: page.summary.pieces.length === 0
            title: texts.t("progress.empty.title")
            text: texts.t("progress.empty.text")
            KanteButton {
                text: texts.t("progress.empty.start")
                onClicked: applicationWindow().show("exercises")
            }
        }

        // Lessons learned, chapter by chapter (QA Q1-09: nothing here after the first lesson).
        ColumnLayout {
            objectName: "lessonsLearned"
            Layout.fillWidth: true
            visible: page.summary.lessons.length > 0
            spacing: KanteStyle.unit(8)

            KanteSectionLabel { text: texts.t("progress.lessons") }
            Repeater {
                model: page.summary.lessons
                delegate: ColumnLayout {
                    required property var modelData
                    Layout.fillWidth: true
                    spacing: KanteStyle.unit(2)
                    QQC2.Label {
                        Layout.fillWidth: true
                        wrapMode: Text.WordWrap
                        text: (modelData.course ? modelData.course + " · " : "") + texts.t("learn.chapter", modelData)
                        color: KanteStyle.strongTextColor
                        font.bold: true
                    }
                    QQC2.Label {
                        Layout.fillWidth: true
                        wrapMode: Text.WordWrap
                        text: modelData.lessons.join(", ")
                        color: KanteStyle.textColor
                    }
                }
            }
        }

        ColumnLayout {
            Layout.fillWidth: true
            visible: page.summary.pieces.length > 0
            spacing: KanteStyle.unit(16)

            QQC2.Label {
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                color: KanteStyle.strongTextColor
                font.pointSize: KanteStyle.defaultFont.pointSize * 1.3
                text: page.weekTime > 0 ? page.weekText : texts.t("progress.week.none")
            }

            KanteSectionLabel { text: texts.t("progress.days") }
            KanteBarChart {
                locale: Qt.locale(texts.t("app.locale"))
                Layout.fillWidth: true
                Layout.preferredHeight: KanteStyle.unit(180)
                // Short days stay visible as bars: under two minutes a day the axis counts
                // seconds (the chart writes "0.4min" for tenths, QA 14.10.).
                readonly property bool inSeconds: Math.max.apply(null, page.days.map(function(d) { return d.minutes })) < 2
                values: page.days.map(function(d) { return inSeconds ? Math.round(d.minutes * 60) : Math.round(d.minutes * 10) / 10 })
                labels: page.days.map(function(d) {
                    var date = new Date(d.start)
                    return date.getDate() + "." + (date.getMonth() + 1) + "."
                })
                highlight: page.dayCount - 1
                axis: true
                unit: inSeconds ? " s" : " min"
                axisTitle: texts.t(inSeconds ? "progress.axis.seconds" : "progress.axis.minutes")
                Accessible.name: texts.t("progress.days")
                Accessible.description: page.weekText
            }

            KanteSectionLabel { text: texts.t("progress.pieces") }
            Repeater {
                model: page.summary.pieces
                delegate: ColumnLayout {
                    required property var modelData
                    Layout.fillWidth: true
                    spacing: KanteStyle.unit(2)
                    RowLayout {
                        Layout.fillWidth: true
                        QQC2.Label {
                            Layout.fillWidth: true
                            elide: Text.ElideRight
                            text: modelData.title + (modelData.artist ? " · " + modelData.artist : "")
                            color: KanteStyle.strongTextColor
                            font.bold: true
                        }
                        // LH-FOR-04: a report for the teacher, one HTML file.
                        KanteButton {
                            text: texts.t("report.export")
                            emphasis: KanteButton.Emphasis.Quiet
                            Accessible.name: texts.t("report.export.name", { title: modelData.title })
                            onClicked: {
                                page.reportSongId = modelData.songId
                                reportDialog.selectedFile = StandardPaths.writableLocation(StandardPaths.DocumentsLocation) + "/" + "kontra-" + modelData.title.replace(/[^A-Za-z0-9äöüÄÖÜß-]+/g, "-") + ".html"
                                reportDialog.open()
                            }
                        }
                    }
                    QQC2.Label {
                        Layout.fillWidth: true
                        wrapMode: Text.WordWrap
                        color: KanteStyle.textColor
                        text: [
                            modelData.best !== null ? texts.t("library.best", { percent: Math.round(modelData.best * 100) }) : "",
                            modelData.bestSpeed !== null ? texts.t("progress.speed", { percent: Math.round(modelData.bestSpeed * 100) }) : "",
                            modelData.practiceMin < 1 ? texts.t("library.underminute") : texts.t("library.minutes", { minutes: Math.round(modelData.practiceMin) }),
                            texts.t(modelData.runs === 1 ? "progress.runs.one" : "progress.runs", { n: modelData.runs })
                        ].filter(function(s) { return s !== "" }).join(" · ")
                    }
                    // Per section (LH-FOR-01): best hit rate, its tempo and its date.
                    Repeater {
                        model: modelData.sections
                        delegate: QQC2.Label {
                            required property var modelData
                            Layout.fillWidth: true
                            wrapMode: Text.WordWrap
                            color: KanteStyle.mutedTextColor
                            text: texts.t("progress.section.best", {
                                label: modelData.label,
                                percent: Math.round(modelData.best * 100),
                                speed: Math.round(modelData.speed * 100),
                                date: page.dateText(modelData.unix)
                            })
                        }
                    }
                    // Workshop tempo over the last 30 days (LH-FOR-02), per section with two runs or more.
                    Repeater {
                        model: modelData.sections.filter(function(sec) { return sec.history.length > 1 })
                        delegate: ColumnLayout {
                            required property var modelData
                            Layout.fillWidth: true
                            Layout.topMargin: KanteStyle.unit(8)
                            spacing: KanteStyle.unit(4)
                            QQC2.Label {
                                text: texts.t("progress.history") + " · " + modelData.label
                                color: KanteStyle.textColor
                            }
                            KanteLineChart {
                                locale: Qt.locale(texts.t("app.locale"))
                                Layout.fillWidth: true
                                Layout.preferredHeight: KanteStyle.unit(140)
                                axis: true
                                unit: "%"
                                minValue: 0
                                series: [
                                    modelData.history.map(function(h) { return Math.round(h.speed * 100) }),
                                    modelData.history.map(function(h) { return Math.round(h.hitRate * 100) })
                                ]
                                labels: modelData.history.map(function(h) { return page.dateText(h.unix) })
                                Accessible.name: texts.t("progress.history") + " · " + modelData.label
                                Accessible.description: modelData.history.map(function(h) {
                                    return page.dateText(h.unix) + ": " + Math.round(h.speed * 100) + " %, " + Math.round(h.hitRate * 100) + " %"
                                }).join("; ")
                            }
                            // x axis: first and last run; legend for the two lines.
                            RowLayout {
                                Layout.fillWidth: true
                                spacing: KanteStyle.unit(12)
                                QQC2.Label {
                                    Layout.fillWidth: true
                                    color: KanteStyle.mutedTextColor
                                    text: texts.t("progress.history.axis", {
                                        from: page.dateText(modelData.history[0].unix),
                                        to: page.dateText(modelData.history[modelData.history.length - 1].unix)
                                    })
                                }
                                Repeater {
                                    model: ["progress.history.speed", "progress.history.rate"]
                                    delegate: RowLayout {
                                        required property int index
                                        required property string modelData
                                        spacing: KanteStyle.unit(4)
                                        KanteSwatch { swatchColor: KanteStyle.dataColor(index); size: KanteSwatch.Size.Small }
                                        QQC2.Label { text: texts.t(modelData); color: KanteStyle.textColor }
                                    }
                                }
                            }
                        }
                    }
                    Rectangle { Layout.fillWidth: true; Layout.topMargin: KanteStyle.unit(8); height: 1; color: KanteStyle.frameColor }
                }
            }
        }
    }

    FileDialog {

        // QA: Qt's dialog in the window, never the desktop portal.

        options: ctl.qaRun ? FileDialog.DontUseNativeDialog : 0
        id: reportDialog
        title: texts.t("dialog.report")
        fileMode: FileDialog.SaveFile
        defaultSuffix: "html"
        nameFilters: [texts.t("report.files") + " (*.html)"]
        onAccepted: ctl.exportReport(page.reportSongId, selectedFile.toString())
    }
}
