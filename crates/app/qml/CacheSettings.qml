import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import Kante

// Settings, stored audio (round 16): each cache with its size, each entry by its song; delete one
// or all.
KanteSettingGroup {
    id: caching

    required property var ctl
    required property var texts
    // Round 16 (P3, P4): prepared backing tracks and separated songs, by song.
    property var caches: JSON.parse(ctl.cachesJson())
    readonly property var cacheGroups: [
        { id: "backing", title: texts.t("cache.backing"), hint: "cache.backing.hint" },
        { id: "stems", title: texts.t("cache.stems"), hint: "cache.stems.hint" }
    ]
    function refreshCaches() { caches = JSON.parse(ctl.cachesJson()) }
    // Preparing or separating ends while the page is open: the list follows.
    Connections {
        target: caching.ctl
        function onBackingLoadingChanged() { caching.refreshCaches() }
        function onStemsJsonChanged() { caching.refreshCaches() }
    }

    title: texts.t("cache.title")
    countText: ""

    Repeater {
        id: cacheGroupsView
        model: caching.cacheGroups
        delegate: ColumnLayout {
            id: group
            required property var modelData
            readonly property var cache: caching.caches[modelData.id]
            Layout.fillWidth: true
            spacing: 0
            KanteSettingRow {
                Layout.fillWidth: true
                title: group.modelData.title
                hint: texts.t(group.modelData.hint, { size: group.cache.total })
                KanteButton {
                    text: texts.t("cache.clear")
                    // Also when only half-written files are left.
                    enabled: group.cache.bytes > 0
                    Accessible.name: texts.t("cache.clear.name", { cache: group.modelData.title })
                    onClicked: {
                        ctl.clearCache(group.modelData.id)
                        caching.refreshCaches()
                    }
                }
            }
            QQC2.Label {
                visible: group.cache.entries.length === 0
                text: texts.t("cache.empty")
                color: KanteStyle.mutedTextColor
            }
            Repeater {
                model: group.cache.entries
                delegate: KanteListRow {
                    id: entry
                    required property var modelData
                    Layout.fillWidth: true
                    text: modelData.name
                    meta: modelData.size
                    focusOnClick: false
                    trailing: KanteButton {
                        text: texts.t("cache.delete")
                        emphasis: KanteButton.Emphasis.Quiet
                        size: KanteButton.Size.Small
                        Accessible.name: texts.t("cache.delete.name", { name: entry.modelData.name })
                        onClicked: {
                            ctl.forgetCached(group.modelData.id, entry.modelData.key)
                            caching.refreshCaches()
                        }
                    }
                }
            }
        }
    }
    QQC2.Label {
        Layout.fillWidth: true
        wrapMode: Text.WordWrap
        color: KanteStyle.mutedTextColor
        text: texts.t("cache.hint")
    }
    // LH-NF-04: audio dropouts since the start, for bug reports.
    QQC2.Label {
        Layout.fillWidth: true
        wrapMode: Text.WordWrap
        color: KanteStyle.mutedTextColor
        font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, false)
        text: texts.t("settings.xruns", { n: ctl.xruns })
        Accessible.name: text
    }
}
