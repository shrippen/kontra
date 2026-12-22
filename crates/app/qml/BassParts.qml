import QtQuick
import QtQuick.Shapes
import QtQuick.Controls as QQC2
import Kante

// A picture of an electric bass with its parts named, for the first lesson: "the pickups" says
// nothing to someone who never held one. The strings of the player's bass; without frets for a
// fretless one. Drawn on a plane of 1000 × 300, scaled to the width.
//
//   Head Nut     Neck         Bridge Jack
//     │  │        │        ▓▓▓▓▓│▓▓▓▓│▓
//   ▐▄▄▄═╪══╪══╪══╪═╪═╪════╝▓▓▓▓▓▓▓▓▓▓▓
//     │        │              │      │
//   Tuners   Frets          Body  Pickups
Item {
    id: figure

    required property var texts
    property int strings: 4
    property bool fretless: false

    readonly property real planeWidth: 1000
    readonly property real planeHeight: 300
    readonly property real unit: width / planeWidth
    readonly property int nutX: 160
    readonly property int bridgeX: 900
    readonly property int neckEndX: 700
    readonly property int neckTop: 134
    readonly property int neckBottom: 172
    readonly property int fretCount: 20
    // Sizes of the drawn parts, on the plane.
    readonly property int stroke: 2
    readonly property int nutWidth: 6
    readonly property int metalWidth: 20
    readonly property int metalHeight: 58
    readonly property int pegWidth: 16
    readonly property int pegHeight: 12
    readonly property int postSize: 8
    readonly property int jackSize: 16

    // Where each name stands (label) and what it points at (at), on the plane.
    readonly property var parts: [
        { key: "tuners", label: 90, at: { x: 90, y: 202 }, above: false },
        { key: "frets", label: 370, at: { x: 370, y: 172 }, above: false },
        { key: "body", label: 690, at: { x: 740, y: 230 }, above: false },
        { key: "pickups", label: 830, at: { x: 818, y: 178 }, above: false },
        { key: "head", label: 60, at: { x: 60, y: 144 }, above: true },
        { key: "nut", label: 160, at: { x: 160, y: 132 }, above: true },
        { key: "neck", label: 430, at: { x: 430, y: 134 }, above: true },
        { key: "bridge", label: 850, at: { x: 902, y: 122 }, above: true },
        { key: "jack", label: 960, at: { x: 946, y: 88 }, above: true }
    ].filter(function(p) { return p.key !== "frets" || !figure.fretless })
    readonly property color line: KanteStyle.mutedTextColor

    // The n-th fret shortens the string by the twelfth root of two each.
    function fretX(n) {
        return nutX + (bridgeX - nutX) * (1 - Math.pow(2, -n / 12))
    }

    implicitHeight: width * planeHeight / planeWidth
    Accessible.role: Accessible.Graphic
    Accessible.name: texts.t("parts.name", {
        parts: parts.map(function(p) { return texts.t("parts." + p.key) }).join(", ")
    })

    // Drawn at the plane's size and scaled, so every number below is on the plane.
    Item {
        width: figure.planeWidth
        height: figure.planeHeight
        scale: figure.unit
        transformOrigin: Item.TopLeft

        Shape {
            anchors.fill: parent
            preferredRendererType: Shape.CurveRenderer
            // Body, then headstock.
            ShapePath {
                strokeColor: figure.line
                strokeWidth: 2
                fillColor: KanteStyle.cardColor
                PathSvg {
                    path: "M 700 174 C 690 202 640 216 612 230 C 594 242 604 258 632 254 C 690 248 724 222 784 230 C 850 240 960 248 976 158 C 986 72 900 48 840 58 C 792 66 772 82 732 70 C 700 58 672 70 670 88 C 670 106 700 112 700 132 Z"
                }
            }
            ShapePath {
                strokeColor: figure.line
                strokeWidth: 2
                fillColor: KanteStyle.cardColor
                PathSvg {
                    path: "M 160 172 C 140 172 132 186 104 188 L 40 192 C 20 192 20 170 34 162 C 24 150 36 134 60 136 L 124 136 C 140 136 146 134 160 134 Z"
                }
            }
        }

        // Tuners: one per string, their posts on the headstock.
        Repeater {
            model: figure.strings
            Item {
                id: tuner
                required property int index
                x: 120 - index * 80 / Math.max(1, figure.strings - 1)
                Rectangle { x: -2; y: 188; width: 2 * figure.stroke; height: figure.pegHeight; color: figure.line }
                Rectangle { x: -8; y: 198; width: figure.pegWidth; height: figure.pegHeight; radius: width / 4; color: figure.line }
                Rectangle { x: -4; y: 170; width: figure.postSize; height: width; radius: width / 2; color: KanteStyle.strongTextColor }
            }
        }

        // Neck with nut and frets.
        Rectangle {
            x: figure.nutX
            y: figure.neckTop
            width: figure.neckEndX - x
            height: figure.neckBottom - y
            color: KanteStyle.backgroundColor
            border { color: figure.line; width: figure.stroke }
        }
        Repeater {
            model: figure.fretless ? 0 : figure.fretCount
            Rectangle {
                required property int index
                x: figure.fretX(index + 1)
                y: figure.neckTop
                width: figure.stroke
                height: figure.neckBottom - y
                color: figure.line
            }
        }
        Rectangle {
            x: figure.nutX - 3
            y: figure.neckTop
            width: figure.nutWidth
            height: figure.neckBottom - y
            color: KanteStyle.strongTextColor
        }

        // Pickups, bridge and jack on the body.
        Repeater {
            model: [768, 826]
            Rectangle {
                required property int modelData
                x: modelData - 10
                y: 124
                width: figure.metalWidth
                height: figure.metalHeight
                radius: figure.stroke
                color: KanteStyle.strongTextColor
            }
        }
        Rectangle { x: figure.bridgeX - 6; y: 124; width: figure.metalWidth; height: figure.metalHeight; color: figure.line }
        Rectangle {
            x: 938
            y: 80
            width: figure.jackSize
            height: width
            radius: width / 2
            color: KanteStyle.backgroundColor
            border { color: KanteStyle.strongTextColor; width: 1.5 * figure.stroke }
        }

        Repeater {
            model: figure.strings
            Rectangle {
                required property int index
                readonly property real gap: (figure.neckBottom - figure.neckTop - 10) / Math.max(1, figure.strings - 1)
                x: 120 - index * 80 / Math.max(1, figure.strings - 1)
                y: figure.neckBottom - 5 - index * gap
                width: figure.bridgeX - x
                // The lowest string is the thickest, at the bottom as on the fretboard.
                height: Math.max(1, 3 - index * 0.5)
                color: KanteStyle.textColor
            }
        }

        // From each name to its part.
        Shape {
            anchors.fill: parent
            preferredRendererType: Shape.CurveRenderer
            ShapePath {
                strokeColor: KanteStyle.focusColor
                strokeWidth: 2
                fillColor: "transparent"
                PathSvg {
                    path: figure.parts.map(function(p) {
                        return "M " + p.label + " " + (p.above ? 30 : 270) + " L " + p.at.x + " " + p.at.y
                    }).join(" ")
                }
            }
        }
    }

    // The names in the font's own size, not scaled.
    Repeater {
        model: figure.parts
        QQC2.Label {
            required property var modelData
            readonly property real middle: modelData.label * figure.unit
            x: Math.max(0, Math.min(figure.width - width, middle - width / 2))
            y: (modelData.above ? 28 * figure.unit - height : 272 * figure.unit)
            text: figure.texts.t("parts." + modelData.key)
            color: KanteStyle.strongTextColor
            Accessible.ignored: true
        }
    }
}
