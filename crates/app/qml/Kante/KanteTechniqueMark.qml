import QtQuick
import QtQuick.Shapes
import "."

/**
 * The sign of a playing technique (Kante 1.31, for Kontra), as written in bass tab: slide
 * "sl", hammer-on "h", pull-off "p", slap "S", pop "P", ghost note "( )", dead note "x"
 * (1.32: muted, no pitch; the tab writes x for its fret). With a `result`
 * it also says how the technique was played, by shape and not by colour alone:
 *
 *   ""         the sign alone (what the score asks for), muted
 *   "played"   a solid frame around the sign
 *   "other"    a solid frame, the sign struck through by a diagonal (another technique)
 *   "unheard"  a dashed frame, struck through, beside the sign (`boxPlace`: or above it), which stays readable
 *              (nothing heard for the note; without a sign, `signVisible` false, around it)
 *
 *   technique  key: "slide", "hammer", "pull", "slap", "pop", "ghost", "dead"; anything else
 *              draws nothing (`drawn` false)
 *   result     "", "played", "other", "unheard"
 *   color      `resultColor` by default: played as a hit, other as a wrong note, unheard
 *              as a missed one, none muted (KanteStyle.noteStateColor)
 *
 * Set the height; `implicitWidth` follows it (wider for "sl" and "( )", and with the box of
 * "unheard"). `signWidth` (1.88) is the part the sign takes: centre that over the note.
 *
 *   signVisible  (1.37) false: no sign, only the result's frame and stroke, drawn only with
 *                a result. For a sign the note already carries, a ghost note's fret in
 *                parentheses in tab: the mark then frames that fret. Without a result it
 *                paints nothing but stays visible, so screen readers still name the technique.
 *
 * Names for screen readers: KanteStyle.techniqueName and techniqueResultName (an app sets
 * their translations once). Used by KanteTabLane, KanteTabStaff and KanteBassStaff.
 */
Item {
    id: mark

    /** Where the box of "unheard" stands. */
    enum Box {
        Beside,
        Above
    }

    property string technique: ""
    property string result: ""
    /** The colour of the result (the default `color`); a quiet view sets `color` muted. */
    readonly property color resultColor: result === "played" ? KanteStyle.noteStateColor("hit")
                                       : result === "other" ? KanteStyle.noteStateColor("wrong")
                                       : result === "unheard" ? KanteStyle.noteStateColor("missed")
                                       : KanteStyle.mutedTextColor
    property color color: resultColor
    /** The tab sign of a technique key, "" for an unknown one. */
    function signOf(key) {
        switch (key) {
        case "slide": return "sl"
        case "hammer": return "h"
        case "pull": return "p"
        case "slap": return "S"
        case "pop": return "P"
        case "ghost": return "( )"
        case "dead": return "x"
        default: return ""
        }
    }
    readonly property string sign: signOf(technique)
    property bool signVisible: true
    readonly property bool framed: result === "played" || result === "other" || result === "unheard"
    readonly property bool drawn: sign !== "" && (signVisible || framed)
    readonly property bool struck: result === "other" || result === "unheard"

    // Stays in the accessibility tree while it draws nothing (a ghost note without a result,
    // signVisible false): screen readers still hear the technique (1.37).
    visible: sign !== ""
    implicitHeight: KanteStyle.unit(14)
    // "Not heard" does not cross out the sign it is about: its box stands to the right.
    readonly property bool aside: signVisible && result === "unheard"
    readonly property real boxSize: Math.round(height * 0.8)
    /** The part the sign takes, left of the box of "unheard". */
    readonly property real signWidth: Math.max(height, label.implicitWidth + height * 0.5)
    /** Above where there is no room beside (1.88): over the sign, outside the item's height. */
    property int boxPlace: KanteTechniqueMark.Box.Beside
    readonly property bool boxAbove: aside && boxPlace === KanteTechniqueMark.Box.Above
    // As wide as the sign needs at the height it is given.
    implicitWidth: signWidth + (aside && !boxAbove ? boxSize : 0)

    Accessible.role: Accessible.Graphic
    Accessible.name: KanteStyle.techniqueName(technique)
                     + (framed ? ", " + KanteStyle.techniqueResultName(result) : "")

    readonly property real stroke: Math.max(1, Math.round(height * 0.09))

    // The font's line per pixel of its size: about 1.2 for DejaVu, 1.45 for Noto CJK.
    FontMetrics { id: metrics; font.family: KanteStyle.monoFont(10, true).family; font.weight: Font.Bold; font.pixelSize: 100 }

    KanteText {
        id: label
        x: ((mark.aside ? mark.signWidth : mark.width) - width) / 2
        anchors.verticalCenter: parent.verticalCenter
        text: mark.sign
        visible: mark.signVisible
        color: mark.color
        font.family: KanteStyle.monoFont(10, true).family
        font.weight: Font.Bold
        // 7 px at least, but never a line higher than the mark, whatever the font.
        font.pixelSize: Math.max(1, Math.min(Math.max(7, Math.round(mark.height * 0.68)),
                                             Math.floor((mark.height - 1) * 100 / metrics.height)))
        Accessible.ignored: true
    }

    // Frame and stroke of the result: over the sign, for "unheard" beside it.
    Item {
        id: box
        objectName: "resultFrame"
        visible: mark.drawn && mark.framed
        x: !mark.aside ? 0 : mark.boxAbove ? (mark.signWidth - width) / 2 : mark.signWidth
        y: !mark.aside ? 0 : mark.boxAbove ? -height : (mark.height - height) / 2
        width: mark.aside ? mark.boxSize : mark.width
        height: mark.aside ? mark.boxSize : mark.height

        Shape {
            anchors.fill: parent
            antialiasing: true
            ShapePath {
                strokeColor: mark.color
                strokeWidth: mark.stroke
                fillColor: "transparent"
                joinStyle: ShapePath.MiterJoin
                strokeStyle: mark.result === "unheard" ? ShapePath.DashLine : ShapePath.SolidLine
                dashPattern: [2, 1.5]
                PathSvg {
                    path: {
                        var a = mark.stroke / 2, w = box.width - a, h = box.height - a
                        return "M " + a + " " + a + " H " + w + " V " + h + " H " + a + " Z"
                    }
                }
            }
        }

        // Struck through: a diagonal from bottom left to top right.
        Shape {
            visible: mark.struck
            anchors.fill: parent
            antialiasing: true
            ShapePath {
                strokeColor: mark.color
                strokeWidth: mark.stroke
                fillColor: "transparent"
                capStyle: ShapePath.SquareCap
                PathSvg {
                    path: "M " + (box.width * 0.18) + " " + (box.height * 0.82)
                          + " L " + (box.width * 0.82) + " " + (box.height * 0.18)
                }
            }
        }
    }
}
