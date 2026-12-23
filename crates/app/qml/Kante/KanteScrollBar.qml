import QtQuick
import "."

/**
 * Scroll bar (Kante): a track the full length and a handle sized by the share of the content in
 * view. Vertical by default, shared by KanteScrollArea and KanteListView: it does not scroll
 * anything itself; the owner binds the three measures and answers the signals.
 *   viewHeight     height of the visible part
 *   contentHeight  height of the whole content
 *   position       the scroll position (contentY)
 *   dragTo(y)     the handle was dragged to this position
 *   page(dir)     the track was clicked; -1 up, 1 down
 *   grabbed()     the handle was pressed
 * Anchor it at the right edge and set `visible` and `width` from outside.
 *
 * With `sideways` set to a Flickable the bar lies flat and scrolls it itself: the measures are
 * then widths and contentX, up is left. Set `visible`, `width` and `height` from outside.
 */
Item {
    id: bar
    objectName: "kanteScrollBar"

    property Flickable sideways: null
    property real viewHeight: sideways ? sideways.width : 0
    property real contentHeight: sideways ? sideways.contentWidth : 0
    property real position: sideways ? sideways.contentX : 0

    signal dragTo(real y)
    signal page(int direction)
    signal grabbed()

    readonly property real maxY: Math.max(0, contentHeight - viewHeight)
    readonly property real length: sideways ? width : height
    readonly property real minHandle: KanteStyle.unit(28)
    readonly property real handleHeight: Math.min(length, Math.max(minHandle, length * viewHeight / Math.max(1, contentHeight)))
    readonly property real room: Math.max(1, length - handleHeight)
    readonly property real handleY: maxY > 0 ? Math.max(0, Math.min(maxY, position)) / maxY * room : 0

    function slide(x) {
        if (sideways) {
            sideways.contentX = Math.max(0, Math.min(maxY, x))
        }
    }

    onDragTo: function (y) {
        slide(y)
    }
    onPage: function (direction) {
        slide(position + direction * viewHeight * 0.9)
    }

    Rectangle {
        id: track
        anchors.fill: parent
        color: KanteStyle.sunkenColor
        radius: KanteStyle.edgeRadius
        border.width: KanteStyle.borderWidth
        border.color: KanteStyle.ruleColor
    }

    Rectangle {
        id: handle
        objectName: "kanteScrollHandle"
        x: bar.sideways ? bar.handleY : KanteStyle.borderWidth
        y: bar.sideways ? KanteStyle.borderWidth : bar.handleY
        width: bar.sideways ? bar.handleHeight : parent.width - 2 * KanteStyle.borderWidth
        height: bar.sideways ? parent.height - 2 * KanteStyle.borderWidth : bar.handleHeight
        radius: KanteStyle.edgeRadius
        color: mouse.dragging ? KanteStyle.focusColor : (mouse.containsMouse ? KanteStyle.accentColor : KanteStyle.mutedTextColor)
        Behavior on color {
            ColorAnimation { duration: KanteStyle.durationFast }
        }
    }

    MouseArea {
        id: mouse
        anchors.fill: parent
        hoverEnabled: true
        // Inside a ListView the list would take a drag over after the drag threshold.
        preventStealing: true
        property bool dragging: false
        property real grabY: 0

        // Where the pointer is along the bar.
        function along(e) {
            return bar.sideways ? e.x : e.y
        }

        onPressed: function (e) {
            const y = along(e)
            const onHandle = y >= bar.handleY && y <= bar.handleY + bar.handleHeight
            if (!onHandle) {
                // Click on the track: one page towards the click.
                bar.page(y < bar.handleY ? -1 : 1)
                return
            }
            dragging = true
            grabY = y - bar.handleY
            bar.grabbed()
        }
        onPositionChanged: function (e) {
            if (!dragging) {
                return
            }
            bar.dragTo((along(e) - grabY) / bar.room * bar.maxY)
        }
        onReleased: dragging = false
        onCanceled: dragging = false
    }
}
