import QtQuick
import QtQuick.Layouts
import Kante

// Start page: today's round in one line and the button that starts it (LH-LRN-22).
KanteHintCard {
    id: card

    // `{summary}` of homeJson.
    property var plan: null
    required property var texts
    signal started()

    visible: plan !== null && plan !== undefined
    tier: KanteHintCard.Tier.Blue
    tierText: texts.t("daily.tier")
    // The steps are the title; the button says how long.
    titleText: visible ? plan.summary : ""
    text: texts.t("daily.hint")

    KanteButton {
        objectName: "dailyStart"
        text: card.texts.t("daily.start")
        Accessible.name: card.texts.t("daily.start")
        onClicked: card.started()
    }
}
