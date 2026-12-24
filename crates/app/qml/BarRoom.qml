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
    /// The bars as the views get them: [{time, numerator, denominator}].
    property var bars: []

    /// Width of a bar in line spacings of the tablature, e.g. 16 for eighths with fingers.
    readonly property real tabSpaces: needed(notes, 2, fretRoom, stringOf)
    /// Width of a bar in staff spaces of the notation; 0 without neighbouring signs.
    readonly property real staffSpaces: needed(staffNotes, 3, signRoom, oneLane)

    // Notes this close after another are one attack, e.g. a rolled chord's 20 ms.
    readonly property real rolled: 0.03
    // Width of one glyph of the signs' mono font per pixel of its size.
    readonly property real glyph: 0.62

    /// How far `note` reaches left and right of its time, in line spacings, as KanteTabStaff
    /// draws it: the number's box, and the finger below right of it.
    function fretRoom(note) {
        var text = note.technique === "dead" ? 1 : String(note.fret).length + (note.technique === "ghost" ? 2 : 0)
        var half = (text * glyph * 0.9 + 0.3) / 2
        var finger = note.finger ? String(note.finger).length * glyph * 0.6 - 0.1 : 0
        return { left: half, right: half + Math.max(0, finger), finger: finger > 0 ? half + finger : 0 }
    }

    /// The sign above a note, in staff spaces, as KanteTechniqueMark draws it: centred, 1.5
    /// wide ("sl" and "( )" more), the "not heard" box of 1.2 to its right.
    function signRoom(note) {
        if (!note.technique) {
            return { left: 0, right: 0, finger: 0 }
        }
        var chars = note.technique === "ghost" ? 3 : note.technique === "slide" ? 2 : 1
        var half = Math.max(1.5, chars * glyph + 0.75) / 2
        return { left: half, right: half + 1.2, finger: 0 }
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

    // What can lie on what: numbers on their own string, a finger (below right) also on the
    // string next to it; signs all share the room above the staff.
    function stringOf(note) {
        return Number(note.string) || 0
    }
    function oneLane() {
        return 0
    }

    /// Seconds per quarter of the first note that tells (0.5: 120 BPM).
    function quarter(list) {
        var note = list.find(function(n) { return n.duration > 0 && n.beats > 0 })
        return note ? note.duration / note.beats : 0.5
    }

    /// Seconds of bar `b`. The last is as long as the one before (a single one as its time
    /// signature says), longer where notes ring past that, as the staffs draw it.
    function barLength(b, list) {
        if (b + 1 < bars.length) {
            return bars[b + 1].time - bars[b].time
        }
        var bar = bars[b]
        var full = b > 0 ? bar.time - bars[b - 1].time
                         : (bar.numerator || 4) * 4 / (bar.denominator || 4) * quarter(list)
        var last = list[list.length - 1]
        return Math.max(full, last.time + (last.duration || last.beats * quarter(list) || 0) - bar.time)
    }

    /// The notes of `list` by attack: those rolled after the first join it.
    function attacks(list) {
        var found = []
        for (var i = 0; i < list.length; i++) {
            if (i === 0 || list[i].time - list[i - 1].time > rolled) {
                found.push([])
            }
            found[found.length - 1].push(list[i])
        }
        return found
    }

    /// The widest bar any note asks for against the one before it that it can lie on: their
    /// room over their share of the bar, and `pads` for the bar's ends.
    function needed(list, pads, roomOf, laneOf) {
        var most = 0, b = 0, before = ({})
        var all = bars.length > 0 ? attacks(list) : []
        for (var i = 0; i < all.length; i++) {
            var time = all[i][0].time
            while (b + 1 < bars.length && bars[b + 1].time <= time + 1e-3) {
                b++
                before = ({})
            }
            var rooms = all[i].map(roomOf)
            for (var n = 0; n < rooms.length; n++) {
                most = Math.max(most, against(before, laneOf(all[i][n]), time, rooms[n], barLength(b, list), pads))
            }
            for (var k = 0; k < rooms.length; k++) {
                before[laneOf(all[i][k])] = { time: time, room: rooms[k] }
            }
        }
        return most
    }

    function against(before, lane, time, room, length, pads) {
        var most = 0
        for (var other = lane - 1; other <= lane + 1; other++) {
            var last = before[other]
            var reach = !last ? 0 : other === lane ? last.room.right : last.room.finger
            if (reach <= 0 || room.left <= 0 || length <= 0) {
                continue
            }
            // Never more than a thirty-second's share: a grace note is no run of notes.
            var share = Math.max(1 / 32, (time - last.time) / length)
            most = Math.max(most, (reach + room.left + 0.15) / share + pads)
        }
        return most
    }
}
