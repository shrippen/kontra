import QtQuick
import Kante

// "?" behind the cent value of a `KanteTunerGauge`, explaining its "ct" (LH-LRN-09). Placed
// inside the gauge: it follows the value in every size.
TermTip {
    topic: "tuner.cents"
    x: parent.centsEnd.x + KanteStyle.unit(4)
    y: parent.centsEnd.y - height / 2
}
