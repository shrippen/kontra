import QtQuick
import Kante

// The notation view's staff, sized to its room. Takes `bars` like KanteBassStaff.
KanteBassStaff {
    id: staff

    // Size factor of the presentation (LH-ANZ-09), 1 otherwise.
    property real presentScale: 1

    // Sized from `layoutSize`, the size the staff lays out at: while a window is dragged it
    // stays until the drag settles (Kante 1.82 settleMs).

    // Most onsets in one bar (PracticePage.densestBar).
    property int densestBar: 0

    // Staff spaces per bar: 18 at least, 2.6 per onset of the densest bar, as the tablature
    // gives each (QA 27.10., M9: sixteenths ran into each other, eight bars in a line).
    readonly property real minBarSpaces: 18
    readonly property real noteSpaces: 2.6
    // Staff spaces the signs of neighbours ask for (BarRoom.staffSpaces), 0 without.
    property real signSpaces: 0
    readonly property real barSpaces: Math.max(minBarSpaces, densestBar * noteSpaces, signSpaces)

    // Smaller where one line does not fit (beamer at 150 %): cut off, its beams ran
    // over the transport (G18). A KanteBassStaff line is 14.5 staff spaces, 16.5 with
    // chord symbols; rehearsal marks add half a space and their own height (the low B
    // was cut, QA Q2-01).
    // Two lines rather than one with room left under it, as long as their staff space
    // keeps three quarters of the wanted one (QA 14.10., presentation at the beamer:
    // two bars and a third of the screen empty).
    // A short piece grows up to half again while all its lines still fit (QA 14.10.);
    // a bar is `barSpaces` staff spaces wide, the clef and key about 8.
    staffSpace: {
        var wanted = KanteStyle.unit(10) * presentScale
        var lineSpaces = (hasChords ? 16.5 : 14.5) + (hasSections ? 0.5 : 0)
        var height = layoutSize.height - (hasSections ? KanteStyle.unit(24) : 0)
        for (var grown = wanted * 1.5; grown > wanted; grown -= wanted * 0.05) {
            var perLine = Math.max(1, Math.floor((layoutSize.width - grown * 8) / (grown * barSpaces)))
            if (Math.ceil(bars.length / perLine) * lineSpaces * grown <= height) {
                return grown
            }
        }
        var line = height / lineSpaces
        return Math.min(wanted, line / 2 >= wanted * 0.75 ? line / 2 : line)
    }
    minBarWidth: staffSpace * barSpaces
    // As many lines as fit, as in the tablature (QA 13.10.: one line, the rest empty).
    systems: Math.max(1, Math.floor(layoutSize.height / systemHeight))
    settleMs: applicationWindow().staffSettleMs
}
