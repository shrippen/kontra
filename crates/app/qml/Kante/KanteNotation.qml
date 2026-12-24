import QtQuick

/**
 * What the note views ask of a written note (KanteBassStaff, KanteTabStaff, KanteTabLane):
 * spelling, note value, rhythm, tempo, the fret as written, endings, the note before on the
 * same string, the shape of a bow and the path of a tablature line's ink.
 * Has no look of its own.
 */
QtObject {
    readonly property var letterPc: [0, 2, 4, 5, 7, 9, 11]

    /** -1, 0 or 1: what the key signature `fifths` does to `letter` (0..6, C..B). */
    function keyAlter(letter, fifths) {
        const sharps = [3, 0, 4, 1, 5, 2, 6], flats = [6, 2, 5, 1, 4, 0, 3]
        const f = Math.max(-7, Math.min(7, fifths))
        const signs = f > 0 ? sharps : flats
        if (signs.slice(0, Math.abs(f)).indexOf(letter) < 0) {
            return 0
        }
        return f > 0 ? 1 : -1
    }

    /**
     * {letter 0..6 (C..B), alter -2..2, octave, pos} of a MIDI pitch; pos 0 = bottom line (G2).
     * A `note` with `letter` and `alter` is spelled as written, else the key `fifths` decides.
     */
    function spell(midi, fifths, note) {
        const best = written(note) || guess(midi, fifths)
        // The octave is the letter's: MIDI 60 as B♯ is B♯3, MIDI 59 as C♭ is C♭4.
        best.octave = Math.floor((midi - best.alter) / 12) - 1
        best.pos = best.octave * 7 + best.letter - 18
        return best
    }
    /** The written spelling of a note, null without both fields. */
    function written(note) {
        if (!note || note.letter === undefined || note.letter === null || note.alter === undefined || note.alter === null) {
            return null
        }
        return { letter: Number(note.letter), alter: Number(note.alter) }
    }
    /** A spelling in the key, else a natural, else a sharp or flat as the key leans. */
    function guess(midi, fifths) {
        const pc = ((midi % 12) + 12) % 12
        const found = []
        for (let l = 0; l < 7; l++) {
            // The nearest way round the octave: -6..6.
            const a = (pc - letterPc[l] + 18) % 12 - 6
            if (Math.abs(a) <= 1) {
                found.push({ letter: l, alter: a })
            }
        }
        const lean = fifths < 0 ? -1 : 1
        return found.find(function (s) { return s.alter === keyAlter(s.letter, fifths) })
            || found.find(function (s) { return s.alter === 0 })
            || found.find(function (s) { return s.alter === lean })
            || { letter: 0, alter: 0 }
    }

    /** Note value of a duration in quarters: {type 0 whole .. 5 32nd, dots, triplet}. */
    function valueOf(beats) {
        const b = Number(beats) || 0
        const bases = [4, 2, 1, 0.5, 0.25, 0.125]
        for (let i = 0; i < bases.length; i++) {
            if (Math.abs(b - bases[i]) < 1e-3) { return { type: i, dots: 0, triplet: false } }
            if (Math.abs(b - bases[i] * 1.5) < 1e-3) { return { type: i, dots: 1, triplet: false } }
            if (Math.abs(b - bases[i] * 1.75) < 1e-3) { return { type: i, dots: 2, triplet: false } }
            if (Math.abs(b - bases[i] * 2 / 3) < 1e-3) { return { type: i, dots: 0, triplet: true } }
        }
        for (let k = 0; k < bases.length; k++) {
            if (b >= bases[k]) { return { type: k, dots: 0, triplet: false } }
        }
        return { type: 5, dots: 0, triplet: false }
    }

    /** Rhythm of a duration in quarters: {level: beams/flags (0 none), stem: 0 none / 1 short / 2 full, dot}. */
    function rhythmOf(beats) {
        const b = Number(beats) || 0
        const bases = [[4, 0, 0], [2, 0, 1], [1, 0, 2], [0.5, 1, 2], [0.25, 2, 2], [0.125, 3, 2]]
        // A triplet takes the beams of the value it is written as: 1/3 an eighth.
        const value = valueOf(b)
        if (value.triplet) {
            return { level: bases[value.type][1], stem: bases[value.type][2], dot: false, triplet: true }
        }
        for (let i = 0; i < bases.length; i++) {
            const base = bases[i][0]
            if (Math.abs(b - base * 1.5) < 1e-3) {
                return { level: bases[i][1], stem: bases[i][2], dot: true }
            }
            if (b >= base - 1e-3) {
                return { level: bases[i][1], stem: bases[i][2], dot: false }
            }
        }
        return { level: 3, stem: 2, dot: false }
    }

    /** Adds to `flags` the 3 under a beamed group or a single stem when `onsets` g..h are all triplets. */
    function markTriplet(flags, onsets, g, h, ls) {
        for (let q = g; q <= h; q++) {
            if (!onsets[q].r.triplet) {
                return
            }
        }
        flags.push({ x: (onsets[g].x + onsets[h].x) / 2 - ls * 0.35, y: onsets[g].y1 + ls * 0.85, glyph: String.fromCharCode(0xE883) })
    }

    /** The fret as written: a ghost note's in parentheses (1.31), a dead note's as x (1.32). */
    function fretText(fret, technique) {
        if (technique === "dead") {
            return "x"
        }
        const text = fret !== undefined ? String(fret) : ""
        return technique === "ghost" && text !== "" ? "(" + text + ")" : text
    }

    /**
     * Per note the index of the one before it on the same string, -1 for none: where a
     * hammer-on or pull-off comes from. Notes without `string` count as one string.
     */
    function previousOnString(notes) {
        const last = ({})
        const before = []
        for (let i = 0; notes && i < notes.length; i++) {
            const s = String(notes[i].string)
            before.push(last[s] !== undefined ? last[s] : -1)
            last[s] = i
        }
        return before
    }
    /** Hammer-on and pull-off link a note to the one before. */
    function isLinked(technique) {
        return technique === "hammer" || technique === "pull"
    }
    /**
     * Seconds per quarter, from the notes (median of time step / beats; 0.5 without): sizes a
     * bar when none or only the start of the last one is given.
     */
    function guessTempo(ns) {
        const steps = []
        for (let k = 0; ns && k + 1 < ns.length; k++) {
            const beats = Number(ns[k].beats) || 0
            if (beats > 0 && Number(ns[k + 1].time) > Number(ns[k].time)) {
                steps.push((Number(ns[k + 1].time) - Number(ns[k].time)) / beats)
            }
        }
        steps.sort(function (a, b) { return a - b })
        return steps.length ? steps[Math.floor(steps.length / 2)] : 0.5
    }
    /** When the last note or rest ends, at `spq` seconds per quarter. */
    function lastSound(ns, rs, spq) {
        let end = 0
        for (let k = 0; ns && k < ns.length; k++) {
            end = Math.max(end, Number(ns[k].time) + (Number(ns[k].beats) || 0) * spq)
        }
        for (let r = 0; rs && r < rs.length; r++) {
            end = Math.max(end, Number(rs[r].time) + (Number(rs[r].beats) || 0) * spq)
        }
        return end
    }
    /** A note's rhythm, with its x and bar: one onset (more notes at the same time join it). */
    function onsetOf(n, i, t, x, b, bar) {
        const dur = Math.max(0, Number(n.duration) || 0)
        const beats = Number(n.beats) || 0
        const spq = dur > 0 && beats > 0 ? dur / beats : (bar.end - bar.time) / 4
        return { t: t, x: x, bar: b, beat: Math.floor((t - bar.time) / spq + 1e-3),
                 r: rhythmOf(beats > 0 ? beats : dur / spq), indices: [i] }
    }

    /** Endings of a bar as a sorted list of numbers ≥ 1: [1, 2] stays, 2 becomes [2], none []. */
    function endingsOf(e) {
        // A list from QML or C++ is not always a JS Array: test for a length.
        const list = e === undefined || e === null ? [] : (typeof e === "object" && e.length !== undefined ? e : [e])
        const out = []
        for (let i = 0; i < list.length; i++) {
            const n = Math.round(Number(list[i]))
            if (n >= 1 && out.indexOf(n) < 0) {
                out.push(n)
            }
        }
        return out.sort(function (a, b) { return a - b })
    }

    /** A filled bow from (x0, y0) to (x1, y1), `hgt` deep and `th` thick (both negative: upwards). */
    function curve(x0, y0, x1, y1, hgt, th) {
        const dx = (x1 - x0) / 3
        return "M " + x0 + " " + y0
            + " C " + (x0 + dx) + " " + (y0 + hgt) + " " + (x1 - dx) + " " + (y1 + hgt) + " " + x1 + " " + y1
            + " C " + (x1 - dx) + " " + (y1 + hgt - th) + " " + (x0 + dx) + " " + (y0 + hgt - th) + " " + x0 + " " + y0 + " Z"
    }

    /**
     * The signs of a key signature going from key `from` to `to`, left to right.
     * [{pos, sign: 1 sharp, -1 flat, 0 natural}], pos as in spell() (0 = bottom line).
     * Naturals never mix with new signs (owner's rule, 1.27): only a change to C shows
     * naturals, for all of the old key; every other change shows just the new key.
     */
    function keySigns(from, to) {
        const sharpPos = [6, 3, 7, 4, 1, 5, 2], flatPos = [2, 5, 1, 4, 0, 3, -1]
        const out = []
        if (from !== to && from !== 0 && to === 0) {
            for (let c = 0; c < Math.abs(from); c++) {
                out.push({ pos: (from > 0 ? sharpPos : flatPos)[c], sign: 0 })
            }
        }
        for (let k = 0; k < Math.abs(to); k++) {
            out.push({ pos: (to > 0 ? sharpPos : flatPos)[k], sign: to > 0 ? 1 : -1 })
        }
        return out
    }

    /** SVG path of the bar lines, stems and beams of a layout: one shape instead of hundreds of rectangles. */
    function inkPath(lines) {
        let d = ""
        for (const r of lines) {
            if (r.kind === "line") {
                continue
            }
            const w = Math.max(1, r.w), h = Math.max(1, r.h)
            d += "M" + Math.round(r.x) + " " + Math.round(r.y) + "h" + w + "v" + h + "h" + (-w) + "z"
        }
        return d
    }

    // ── Technique signs on a tablature line ──────────────────────────
    // Widths and heights are measured: fonts differ (mono digits 0.5 to 0.64 of their size).
    readonly property FontMetrics meter: FontMetrics {}
    // Tells the width of a technique sign and its box; not on the page.
    readonly property KanteTechniqueMark probe: KanteTechniqueMark {}
    /** {w, h} of `text` in `font`. */
    function textSize(font, text) {
        meter.font = font
        return { w: Math.ceil(meter.advanceWidth(String(text))), h: Math.ceil(meter.height) }
    }
    /** The font of fret numbers (0.9 ls) and of fingerings and labels (0.6 ls). */
    function tabFont(family, pixels) {
        return Qt.font({ family: family, pixelSize: Math.round(pixels), weight: Font.Bold })
    }

    /** Rectangles by x, so that a sign is only held against its neighbours. */
    function grid(cell) {
        const cells = ({})
        const span = function (r) {
            const found = []
            for (let k = Math.floor(r.x / cell); k <= Math.floor((r.x + r.w) / cell); k++) {
                found.push(k)
            }
            return found
        }
        const cuts = function (a, b) {
            return a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
        }

        return {
            add: function (r) {
                for (const k of span(r)) {
                    cells[k] = cells[k] || []
                    cells[k].push(r)
                }
            },
            free: function (r) {
                return !span(r).some(function (k) { return (cells[k] || []).some(function (o) { return cuts(r, o) }) })
            }
        }
    }
    /** `notes` or frets by time: a list per onset; frets from the lowest drawn line up. */
    function onsetsOf(items) {
        const found = []
        for (let i = 0; items && i < items.length; i++) {
            const last = found[found.length - 1]
            if (last && Math.abs(items[i].time - last[0].time) <= 1e-3) {
                last.push(items[i])
                continue
            }
            found.push([items[i]])
        }
        for (const onset of found) {
            onset.sort(function (a, b) { return (b.y - a.y) || 0 })
        }
        return found
    }
    /**
     * The number says the sign itself: a ghost note's parentheses, and the x of several dead
     * notes struck at once.
     */
    function onNumber(technique, onset) {
        return technique === "ghost"
            || (technique === "dead" && onset.filter(function (n) { return n.technique === "dead" }).length > 1)
    }
    /** A sign of its own to place. */
    function takesRoom(technique, onset) {
        const known = ["slide", "hammer", "pull", "slap", "pop", "dead"].indexOf(technique) >= 0
        return known && !onNumber(technique, onset)
    }
    /**
     * The most signs at one time in the piece: the rows above the staff. From the notes
     * alone, so a line keeps its height while results come in.
     */
    function signLevels(notes) {
        return onsetsOf(notes).reduce(function (most, onset) {
            const signs = onset.filter(function (n) { return takesRoom(n.technique, onset) })
            return Math.max(most, signs.length)
        }, 0)
    }
    /** The box of fret number `f`, as KanteTabStaff draws it. */
    function fretRect(f, line) {
        const w = textSize(tabFont(line.family, line.ls * 0.9), f.text).w + line.ls * 0.3, h = Math.round(line.ls * 0.95)
        return { x: f.x - w / 2, y: f.y - h / 2, w: w, h: h }
    }
    /** Everything a sign must not cover: numbers, fingerings, labels, state signs, bar numbers. */
    function obstacles(frets, line) {
        const ls = line.ls, taken = grid(ls * 4)
        const small = tabFont(line.family, ls * 0.6), mark = Math.round(ls * 0.95)
        const numbers = KanteStyle.monoFont(KanteStyle.labelFont().pointSize * line.scale, false)
        for (const f of frets) {
            f.box = fretRect(f, line)
            taken.add(f.box)
            if (f.finger !== "") {
                const size = textSize(small, f.finger)
                taken.add({ x: f.box.x + f.box.w - ls * 0.1, y: f.y, w: size.w, h: size.h })
            }
            if (f.label !== "") {
                const size = textSize(small, f.label)
                taken.add({ x: f.x - size.w / 2, y: f.box.y - size.h, w: size.w, h: size.h })
            }
            // The state sign over the onset, shown or not: states change without a layout.
            taken.add({ x: f.x - mark / 2, y: line.markY - mark / 2, w: mark, h: mark })
        }
        for (const head of line.heads) {
            if (head.number !== undefined) {
                const size = textSize(numbers, head.number)
                taken.add({ x: head.x, y: line.markY - ls * 0.65, w: size.w + 4, h: size.h })
            }
        }
        return taken
    }
    /**
     * Where a sign of width `w` may stand, best first, as [left, top, box above]. "h" and "p"
     * between the two notes (beside the string, a row up, right before the note), the others
     * right of their number (or a row up, towards the next); last over the own note in the
     * rows above the staff (`line.levels`), which only their signs use.
     */
    function slots(f, w, step, line) {
        const above = []
        for (let k = 0; k < line.levels; k++) {
            above.push([f.x - w / 2, line.topRow - k * line.ls * 1.8 - Math.round(line.ls * 0.95), true, "top"])
        }
        return near(f, w, step, line).concat(above)
    }
    /** The slots beside the note. */
    function near(f, w, step, line) {
        const ls = line.ls, h = Math.round(ls * 0.95), box = f.box
        const level = f.y - h, up = box.y - h
        if (!isLinked(f.technique)) {
            const next = f.x + (step - w) / 2
            return [[box.x + box.w, level, false], [box.x + box.w, level, true], [next, up, false], [next, up, true]]
        }

        const before = [box.x - w, level, true]
        if (isNaN(f.fromX)) {
            return [before]
        }
        const mid = (f.fromX + f.x - w) / 2
        return [[mid, level, false], [mid, level, true], [mid, up, false], [mid, up, true], before]
    }
    /** The sign and the box of "unheard" at a slot, both counted: a result must not move a sign. */
    function slotRects(slot, w, box, ls) {
        const h = Math.round(ls * 0.95), x = slot[0], y = slot[1]
        const beside = { x: x + w, y: y + (h - box) / 2, w: box, h: box }
        const above = { x: x + (w - box) / 2, y: y - box, w: box, h: box }
        return [{ x: x, y: y, w: w, h: h }, slot[2] ? above : beside]
    }
    /**
     * Sets `onNumber` on each fret and `place` {x, y, above} (the sign's left and top on the
     * line) on each with a sign of its own: the first of its slots that covers nothing.
     * `line`: {ls, left, right (the room for signs), topRow (the bottom of the rows above the
     * staff), levels (their number), markY (middle of the state signs), heads, family (of the
     * numbers), scale (of the bar numbers' label font)}.
     */
    function placeSigns(frets, line) {
        const taken = obstacles(frets, line)

        const onsets = onsetsOf(frets)
        onsets.forEach(function (onset, i) {
            const after = i + 1 < onsets.length ? onsets[i + 1][0].x : line.end
            for (const f of onset) {
                f.onNumber = onNumber(f.technique, onset)
                if (takesRoom(f.technique, onset)) {
                    place(f, after - f.x, line, taken)
                }
            }
        })
    }
    /** The place of one sign, taken from then on. */
    function place(f, step, line, taken) {
        const ls = line.ls, h = Math.round(ls * 0.95)
        const fits = function (r) {
            return r.x >= line.left && r.x + r.w <= line.right && taken.free(r)
        }

        probe.height = h
        probe.technique = f.technique
        const w = probe.signWidth, box = probe.boxSize
        const all = slots(f, w, step, line)
        // Only the rows above the staff reach higher than the state signs' top.
        const slot = all.find(function (s) {
            return slotRects(s, w, box, ls).every(function (r) { return (s[3] === "top" || r.y >= line.topRow) && fits(r) })
        }) || all[all.length - 1]
        f.place = { x: slot[0], y: slot[1], above: slot[2] }
        for (const r of slotRects(slot, w, box, ls)) {
            taken.add(r)
        }
    }
}
