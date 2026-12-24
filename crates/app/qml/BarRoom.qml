import QtQuick

// How wide a bar has to be for what stands at its notes (review #453): fret numbers with the
// written finger and ghost brackets in the tablature, the signs of two neighbours in the
// notation. From all notes of the piece, so covering some moves nothing.
//
//   |  10₁  12₃ |     number, finger, gap, next number: none lies on the next
QtObject {
    /// The tablature's notes and the notation's, one entry per note, sorted by time.
    property var notes: []
    property var staffNotes: []
    /// Bar start times in seconds.
    property var times: []

    /// Width of a bar in line spacings of the tablature, e.g. 16 for eighths with fingers.
    readonly property real tabSpaces: needed(notes, 2, fretRoom)
    /// Width of a bar in staff spaces of the notation; 0 without neighbouring signs.
    readonly property real staffSpaces: needed(staffNotes, 3, signRoom)

    // Width of one glyph of the signs' mono font per pixel of its size.
    readonly property real glyph: 0.62

    /// How far `note` reaches left and right of its time, in line spacings, as KanteTabStaff
    /// draws it: the number's box, and the finger below right of it.
    function fretRoom(note) {
        var text = note.technique === "dead" ? 1 : String(note.fret).length + (note.technique === "ghost" ? 2 : 0)
        var half = (text * glyph * 0.9 + 0.3) / 2
        var finger = note.finger ? String(note.finger).length * glyph * 0.6 - 0.1 : 0
        return { left: half, right: half + Math.max(0, finger) }
    }

    /// The sign above a note, in staff spaces, as KanteTechniqueMark draws it: centred, 1.5
    /// wide ("sl" and "( )" more), the "not heard" box of 1.2 to its right.
    function signRoom(note) {
        if (!note.technique) {
            return { left: 0, right: 0 }
        }
        var chars = note.technique === "ghost" ? 3 : note.technique === "slide" ? 2 : 1
        var half = Math.max(1.5, chars * glyph + 0.75) / 2
        return { left: half, right: half + 1.2 }
    }

    /// How far a tablature in fill mode may grow its lines: the bars per line stay while it
    /// grows, so the numbers must still fit them. The header takes about six spacings.
    function growth(tab) {
        if (tabSpaces <= 0 || tab.basePerSystem <= 0) {
            return 1.5
        }
        var room = (tab.layoutSize.width - tab.baseLs * 6) / tab.basePerSystem
        return Math.max(1, Math.min(1.5, room / (tabSpaces * tab.baseLs)))
    }

    /// The widest bar any two neighbours in one bar ask for: their room over their share of
    /// the bar, and `pads` for the bar's ends. A chord takes its widest note.
    function needed(list, pads, roomOf) {
        var most = 0, bar = 0, last = null
        for (var i = 0; i < list.length; ) {
            var time = list[i].time, room = { left: 0, right: 0 }
            for (; i < list.length && list[i].time - time < 1e-3; i++) {
                var one = roomOf(list[i])
                room = { left: Math.max(room.left, one.left), right: Math.max(room.right, one.right) }
            }
            while (bar + 1 < times.length && times[bar + 1] <= time + 1e-3) {
                bar++
                last = null
            }
            var length = bar + 1 < times.length ? times[bar + 1] - times[bar] : times[bar] - times[bar - 1]
            if (last !== null && last.right > 0 && room.left > 0 && length > 0) {
                // Never more than a thirty-second's share: a rolled chord is no run of notes.
                var share = Math.max(1 / 32, (time - last.time) / length)
                most = Math.max(most, (last.right + room.left + 0.15) / share + pads)
            }
            last = { time: time, right: room.right }
        }
        return most
    }
}
