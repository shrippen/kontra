import QtQuick

// Which notes the views show: not those of a blind probe (DIDAKTIK I1), nor those of a call and
// its answer until the player failed at it twice (LH-LRN-19). A view counts only the notes it
// has, so a mark for a note goes to `places[index]`.
//
//   notes    0 1 2 3 4 5      call 1 (0 1 2) hidden
//   shown          3 4 5
//   places  -1-1-1 0 1 2
QtObject {
    /// Hidden stretches: "[[from, to], …]" in seconds, the end exclusive.
    property string hidden: "[]"
    /// Every note hidden.
    property bool all: false
    /// Start of every note in seconds.
    property var times: []

    readonly property var spans: JSON.parse(hidden)
    /// Per note its index among the shown ones; −1: hidden.
    readonly property var places: {
        var next = 0
        return times.map(function(time) { return covers(time) ? -1 : next++ })
    }

    function covers(time) {
        return all || spans.some(function(span) { return time >= span[0] && time < span[1] })
    }

    /// The note a view has at `place`, among all notes; −1: none.
    function noteAt(place) {
        return place < 0 ? -1 : places.indexOf(place)
    }

    /// The shown ones of `list`, one entry per note.
    function uncovered(list) {
        return list.filter(function(note, index) { return places[index] >= 0 })
    }
}
