import QtQuick

/**
 * What KanteBassStaff and KanteTabStaff share besides their notation (Kante 1.35, 1.81):
 * the room the layout uses, the layouts of the lines on show and how they come and go, the loop
 * cut into lines, and the lookups in time (note and bar at a time, bar label). Has no look of
 * its own.
 *
 *   room        `width`, `height`, `spacing`, `minBarWidth` follow the staff. The layout takes
 *               them over at once, or `settleMs` after the last change (while a window is
 *               dragged the drawn lines stay), as `layoutSize`, `layoutSpacing`,
 *               `layoutMinBarWidth`.
 *   lines       a line keeps its layout (`lineCache` by line index) while it stays in view, so
 *               a page turn lays out only the line that comes in. Any change of `inputs`
 *               lays all out again, once per turn of the event loop however many inputs
 *               changed. `layoutLine(first, per)` is the staff's own layout of one line;
 *               `lineModel` holds the line indexes on show. `lineAdd`, `lineRemove`,
 *               `lineDisplaced` are the ListView's transitions.
 *   loop        cutLoop() cuts the loop range into lines; `headerWidth`, `barWidth` locate a bar.
 *   grid        xOf(): x of a time in a bar. `alignTo` (1.86) names a second staff with the same
 *               bars: header and bar padding are then the wider of both, so a time has the
 *               same x in both.
 *   time        lastAtOrBefore(), barAt(), barLabel(), loopX(): what the staffs ask of a time,
 *               with `times` (KanteBarTimes, shared with the lanes).
 */
QtObject {
    id: frame

    property real width: 0
    property real height: 0
    property real spacing: 0
    property real minBarWidth: 0
    /** Wait after the last change of the room before laying out again, in ms; 0: at once. */
    property int settleMs: 0

    property size layoutSize: Qt.size(0, 0)
    property real layoutSpacing: spacing
    property real layoutMinBarWidth: minBarWidth

    /** Shown long enough that its room has settled: before, a change of the room (a page still
     *  laying out) lands at once instead of growing in (Kontra 12.11.). */
    property bool grown: false

    property int perSystem: 1
    property int firstBar: 0
    property int systems: 1
    property int barCount: 0
    /** The staff's header and bar widths on a line, for loopX(). */
    property real headerWidth: 0
    property real barWidth: 0
    /** The staff and the one it lines up with (1.86). Each has `ownHeaderWidth`, `padLeft(b)`,
     *  `ownPadRight` (what its notation needs by itself), `barList`, and
     *  `gridInputs`, all that these depend on. */
    property var staff: null
    property var alignTo: null
    readonly property real sharedHeader: !staff ? 0
        : Math.max(staff.ownHeaderWidth, alignTo ? alignTo.ownHeaderWidth : 0)
    /** What the partner's part of xOf() depends on, for the staff's `inputs`. */
    readonly property var partnerInputs: alignTo ? alignTo.gridInputs : null
    /** Everything the layout of a line depends on; a new value lays all lines out again. */
    property var inputs: []
    /** function (first, per): the layout of the one line that starts at bar `first`. */
    property var layoutLine

    property var lineCache: ({})
    property bool lineCacheStale: false
    property int lineRevision: 0
    readonly property ListModel lineModel: ListModel {}

    // How the lines change (a page turn): the new one fades in, the old one out, the rest move.
    readonly property Transition lineAdd: Transition {
        enabled: KanteStyle.animate && frame.grown
        NumberAnimation { property: "opacity"; from: 0; to: 1; duration: KanteStyle.duration }
    }
    readonly property Transition lineRemove: Transition {
        enabled: KanteStyle.animate && frame.grown
        NumberAnimation { property: "opacity"; to: 0; duration: KanteStyle.durationFast }
    }
    readonly property Transition lineDisplaced: Transition {
        enabled: KanteStyle.animate && frame.grown
        NumberAnimation { property: "y"; duration: KanteStyle.duration; easing.type: Easing.OutCubic }
    }

    readonly property KanteBarTimes times: KanteBarTimes {}

    function takeSize() {
        layoutSize = Qt.size(width, height)
        layoutSpacing = spacing
        layoutMinBarWidth = minBarWidth
    }
    function sizeChanged() {
        if (settleMs <= 0 || layoutSize.width <= 0) {
            takeSize()
            return
        }
        settleTimer.restart()
    }
    onWidthChanged: sizeChanged()
    onHeightChanged: sizeChanged()
    onSpacingChanged: sizeChanged()
    onMinBarWidthChanged: sizeChanged()

    readonly property Timer settleTimer: Timer {
        interval: frame.settleMs
        onTriggered: frame.takeSize()
    }
    readonly property Timer grownTimer: Timer {
        running: frame.layoutSize.width > 0
        interval: KanteStyle.durationSlow
        onTriggered: frame.grown = true
    }

    onInputsChanged: {
        lineCacheStale = true
        Qt.callLater(syncLines)
    }
    onFirstBarChanged: Qt.callLater(syncLines)
    onSystemsChanged: Qt.callLater(syncLines)

    function syncLines() {
        const per = perSystem
        const top = Math.floor(firstBar / per)
        const want = []
        for (let k = 0; k < systems; k++) {
            if ((top + k) * per < barCount) {
                want.push(top + k)
            }
        }

        const cache = lineCacheStale ? ({}) : lineCache
        for (const n of want) {
            if (!cache[n]) {
                cache[n] = layoutLine(n * per, per)
            }
        }
        lineCache = cache
        lineCacheStale = false
        lineRevision++

        // The model keeps the lines that stay and adds or drops the others (A1, A2).
        for (let i = lineModel.count - 1; i >= 0; i--) {
            if (want.indexOf(lineModel.get(i).lineIndex) < 0) {
                lineModel.remove(i)
            }
        }
        for (let k = 0; k < want.length; k++) {
            if (k < lineModel.count && lineModel.get(k).lineIndex === want[k]) {
                continue
            }
            lineModel.insert(k, { lineIndex: want[k] })
        }
    }

    /** Index of the last entry of `list` (sorted by `time`) at or before time t; -1 before the first. */
    function lastAtOrBefore(list, t) {
        return times.lastAtOrBefore(list, t)
    }
    /** The bar of `bars` at time t; the first bar before the start. */
    function barAt(bars, t) {
        return Math.max(0, lastAtOrBefore(bars, t))
    }
    /** Label of a bar: see KanteBarTimes.labelOf. */
    function barLabel(o, i) {
        return times.labelOf(o, i)
    }
    /** True when an entry of `list` (sorted by `time`) starts at t or later. */
    function startsPast(list, t) {
        return !!list && list.length > 0 && Number(list[list.length - 1].time) >= t - 1e-3
    }
    /** `bars` cut to the `count` given ones: a staff may add bars for notes past them, beside
     *  another staff both must show the same bars. A note that starts past the last given bar
     *  (a slow ending) stretches it to `soundEnd`; one that only rings on does not. */
    function joinedEnd(bars, count, notes, rests, soundEnd) {
        if (!alignTo || count < 1 || bars.length <= count) {
            return bars
        }
        const out = bars.slice(0, count)
        const last = out[count - 1]
        if (startsPast(notes, last.end) || startsPast(rests, last.end)) {
            last.end = soundEnd
        }
        return out
    }
    /** Bar b of the other staff; none alone or without the same bars, then each keeps its grid. */
    function twinBar(bars, b) {
        return alignTo && alignTo.barList.length === bars.length ? alignTo.barList[b] : null
    }
    /** x of time t in bar b of `bars` on its line, inside the bar's padding. */
    function xOf(bars, t, b) {
        const bar = bars[b]
        const left = Math.max(staff.padLeft(b), alignTo ? alignTo.padLeft(b) : 0)
        const right = Math.max(staff.ownPadRight, alignTo ? alignTo.ownPadRight : 0)
        // The last bar ends with the later of both staffs.
        const twin = twinBar(bars, b)
        const end = twin ? Math.max(bar.end, twin.end) : bar.end
        const share = (t - bar.time) / Math.max(1e-6, end - bar.time)
        return headerWidth + ((b - firstBar) % perSystem) * barWidth + left
            + Math.max(0, Math.min(1, share)) * (barWidth - left - right)
    }
    /**
     * x of a loop edge at time t in bar b: on the bar line at a bar start or end, else
     * `xOf(t, b)`, the staff's own x of a time in a bar.
     */
    function loopX(bars, t, b, xOf) {
        const bar = bars[b]
        const left = headerWidth + ((b - firstBar) % perSystem) * barWidth
        if (Math.abs(t - bar.time) < 1e-3) {
            return left
        }
        // The staffs may end the last bar apart, by a note that rings on.
        const twin = twinBar(bars, b)
        if (Math.abs(t - bar.end) < 1e-3 || (twin && Math.abs(t - twin.end) < 1e-3)) {
            return left + barWidth
        }
        return xOf(t, b)
    }

    /**
     * The loop cut into lines: per line the part of [from, to] it shows: [{x, w, sys, left,
     * right}]. left / right: the loop starts / ends on this line (bracket edge), else it runs
     * on (open edge). `bl` the bars with `time` and `end`; `xOf(t, b)` the staff's x of a time
     * in a bar.
     */
    function cutLoop(first, per, nsys, w, bl, from, to, xOf) {
        const out = []
        if (w <= 0 || bl.length === 0 || from < 0 || to <= from) {
            return out
        }

        const last = Math.min(bl.length - 1, first + per * nsys - 1)
        for (let s = 0; s < nsys; s++) {
            const b0 = first + s * per
            const b1 = Math.min(last, b0 + per - 1)
            if (b1 < b0) {
                break
            }
            const t0 = Math.max(from, bl[b0].time)
            const t1 = Math.min(to, bl[b1].end)
            if (t1 <= t0 + 1e-6) {
                continue
            }

            // The bar of each edge, kept on this line; the end belongs to the bar before it.
            const x0 = loopX(bl, t0, Math.max(b0, Math.min(b1, barAt(bl, t0))), xOf)
            const x1 = loopX(bl, t1, Math.max(b0, Math.min(b1, barAt(bl, t1 - 1e-3))), xOf)
            out.push({ x: x0, w: Math.max(1, x1 - x0), sys: s, left: from >= bl[b0].time - 1e-6,
                       right: to <= bl[b1].end + 1e-6 })
        }
        return out
    }
}
