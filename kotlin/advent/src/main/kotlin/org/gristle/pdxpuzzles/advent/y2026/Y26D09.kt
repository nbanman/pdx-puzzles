package org.gristle.pdxpuzzles.advent.y2026

import org.gristle.pdxpuzzles.advent.utilities.Day
import org.gristle.pdxpuzzles.utilities.enums.Nsew
import org.gristle.pdxpuzzles.utilities.objects.Coord
import org.gristle.pdxpuzzles.utilities.objects.Grid
import org.gristle.pdxpuzzles.utilities.objects.MutableGrid
import org.gristle.pdxpuzzles.utilities.objects.StringGrid
import org.gristle.pdxpuzzles.utilities.objects.toMutableGrid
import kotlin.collections.count
import kotlin.sequences.map

class Y26D09(input: String) : Day {
    @JvmInline
    value class Tile(val i: Int) {
        fun blocked() = i ushr 4
        fun open() = i and 0xf
        fun equivocal() = (blocked() or open()).inv() and 0xf

        fun setOpen(dir: Nsew): Tile {
            val bit = when (dir) {
                Nsew.NORTH -> 8
                Nsew.SOUTH -> 4
                Nsew.EAST -> 2
                Nsew.WEST -> 1
            }
            return Tile(i or bit).sync()
        }

        fun sync(): Tile {
            var i = i
            if ((i and 0xf).countOneBits() == 2) {
                i = i or (i.inv() shl 4 and 0xff)
            }
            if ((i ushr 4).countOneBits() == 2) {
                i = i or (i.inv() and 0xff ushr 4)
            }
            return Tile(i)
        }

        fun resolved() = blocked().countOneBits() >= 2

        fun toChar(): Char = when (blocked()) {
            0xf -> '#'
            0x3 -> '|'
            0xc -> '-'
            0x9 -> 'F'
            0xa -> '7'
            0x5 -> 'L'
            0x6 -> 'J'
            else -> '.'
        }

        override fun toString(): String {
            return "B: ${blocked().toString(2).padStart(4, '0')}, O: ${open().toString(2).padStart(4, '0')}, '${toChar()}'"
        }

        companion object {
            fun from(c: Char) = Tile(when (c) {
                '#' -> 0xf0
                '|' -> 0x3c
                '-' -> 0xc3
                '.' -> 0x00
                'F' -> 0x96
                '7' -> 0xa5
                'L' -> 0x5a
                'J' -> 0x69
                else -> error("unreachable")
            })
        }
    }

    private fun Int.toDir() = when (this) {
        1 -> Nsew.WEST
        2 -> Nsew.EAST
        4 -> Nsew.SOUTH
        8 -> Nsew.NORTH
        else -> throw IllegalArgumentException()
    }

    private fun Int.toDirs() = generateSequence(this) { it ushr 1 }
        .takeWhile { it != 0 }
        .withIndex()
        .filter { [_, bits] -> bits and 1 == 1 }
        .map { [idx, bits] -> ((bits and 1) shl idx).toDir() }

    private val board = let {
        val sg = StringGrid(input)
        sg.map { Tile.from(it) }.toMutableGrid(sg.width)
    }

    private val traces: MutableList<Pair<Pair<Coord, Nsew>, Pair<Coord, Nsew>>?> = MutableList(board.size) { null }

    private fun updateTraces(pos: Coord, tile: Tile) {
        // get neighbor info
        val neighborTrace = generateSequence(tile.open()) { it ushr 1 }
            .takeWhile { it != 0 }
            .withIndex()
            .filter { [_, bits] -> bits and 1 == 1 }
            .map { [idx, _] ->
                val dir = (1 shl idx).toDir()
                val adjPos = pos.move(dir)
                val idx = board.indexOf(adjPos)
                val trace = traces[idx]
                    ?.let { [a, b] ->
                        if (pos == a.first.move(a.second)) b else a
                    }
                dir to trace
            }.toList()
        val endA = neighborTrace[0].let { [b, a] -> a ?: (pos to b) }
        val endB = neighborTrace[1].let { [b, a] -> a ?: (pos to b) }
        val end = endA to endB
        when (neighborTrace.count { it.second != null }) {
            0 -> {
                traces[board.indexOf(pos)] = end
            }
            1 -> {
                val other = neighborTrace
                    .first { [_, adj] -> adj != null }
                    .second!!
                    .first
                traces[board.indexOf(pos)] = end
                traces[board.indexOf(other)] = end
            }
            2 -> {
                val others = neighborTrace.map { it.second!!.first }
                traces[board.indexOf(others[0])] = end
                traces[board.indexOf(others[1])] = end
            }
        }
    }

    init {
        for ([pos, tile] in board.withCoord()) {
            if (tile.open().countOneBits() == 2) {
                updateTraces(pos, tile)
            }
        }
    }

    private fun<T> MutableList<T>.swapRemoveAt(index: Int): T {
        val removed = this[index]
        this[index] = this.last()
        removeLast()
        return removed
    }

    private val adjValues: List<Pair<(Coord) -> Coord, Int>> = listOf(
        { pos: Coord -> pos.north() } to 0x44,
        { pos: Coord -> pos.south() } to 0x88,
        { pos: Coord -> pos.east() } to 0x11,
        { pos: Coord -> pos.west() } to 0x22,
)

    private fun deduce(board: MutableGrid<Tile>, part2: Boolean) {
        val unresolved = board.asSequence()
            .withIndex()
            .mapNotNull { [idx, tile] ->
                if (tile.resolved()) {
                    null
                } else {
                    idx
                }
            }.toMutableList()
        var changed = true
        while (unresolved.isNotEmpty() && changed) {
            changed = false
            var idx = unresolved.lastIndex
            while (idx >= 0) {
                val pos = board.coordOf(unresolved[idx])
                val tile = board[pos]
                val neighborsState = adjValues
                    .fold(0) { acc, [move, mask] ->
                        val adjPos = board.getOrNull(move(pos)) ?: Tile(0xf0)
                        acc or (adjPos.i and mask)
                    }
                    .let { st -> ((st and 0b10101010) ushr 1) or ((st and 0b01010101) shl 1) }
                var updatedTile = Tile(neighborsState or tile.i).sync()
                if (updatedTile == tile && part2) {
                    if (tile.open().countOneBits() == 1 && tile.blocked().countOneBits() == 1) {
                        // find where pipe behind goes
                        val dir = tile.open().toDir()
                        val adjPos = pos.move(dir)
                        val end = traces[board.indexOf(adjPos)]
                            ?.let { [a, b] ->
                                if (a.first.move(a.second) == pos) b else a
                            }
                        if (end != null) {
                            val [a, b] = tile.equivocal().toDirs().toList()
                            if (end.first.move(end.second) == pos.move(a)) {
                                updatedTile = tile.setOpen(b)
                            } else if (end.first.move(end.second) == pos.move(b)) {
                                updatedTile = tile.setOpen(a)
                            }
                        }
                    }
                }
                if (updatedTile != tile) {
                    changed = true
                    board[pos] = updatedTile
                    if (updatedTile.resolved()) {
                        updateTraces(pos, updatedTile)
                        unresolved.swapRemoveAt(idx)
                        if (idx != unresolved.size) continue
                    }
                }
                idx--
            }
        }
    }

    fun microseconds(board: Grid<Tile>): Long = board.asSequence()
        .mapIndexed { idx, tile ->
            (val x, val y) = board.coordOf(idx)
            val ms = when (tile.i and 0xf) {
                12 -> 2
                3 -> 3
                6 -> 5
                5 -> 7
                10 -> 11
                9 -> 13
                else -> 0
            }
            ms * (1L + y + 1000 * x)
        }.sum()

    override fun part1(): Long {
        deduce(board, false)
        return microseconds(board)
    }

    override fun part2(): Long {
        deduce(board, true)
        return microseconds(board)
    }
}

fun main() = Day.runDay(Y26D09::class)

@Suppress("unused")
private val test = listOf("""...#..
......
F...F.
L..7..
......
...#..
""", """..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
""")

//    Class creation: 36ms
//    Part 1: 7900614718 (57ms)
//    Part 2: 8724107804 (24ms)
//    Total time: 118ms