package org.gristle.pdxpuzzles.advent.y2026

import org.gristle.pdxpuzzles.advent.utilities.Day
import org.gristle.pdxpuzzles.utilities.objects.Coord
import org.gristle.pdxpuzzles.utilities.objects.Grid
import org.gristle.pdxpuzzles.utilities.objects.toGrid
import org.gristle.pdxpuzzles.utilities.parsing.getIntList
import kotlin.math.sqrt

class Y26D06(input: String) : Day {
    private val wires: List<Int> = let {
        val instructions: Map<Int, MutableList<Int>> = buildMap<Int, MutableList<Int>> {
            for (instruction in input.lines()) {
                val lights = instruction.getIntList()
                val id = lights[0]
                for (edge in lights.drop(1)) {
                    getOrPut(id) { mutableListOf() }.add(edge)
                    getOrPut(edge) { mutableListOf() }.add(id)
                }
            }
        }
        val wires = MutableList(instructions.size) { 0 }
        val width = sqrt(instructions.size.toFloat()).toInt()
        val [start, startEdges] = instructions.entries.first { [_, edges] ->
            edges.size == 2
        }
        wires[0] = start
        val a = startEdges[0]
        val b = startEdges[1]
        wires[1] = a
        wires[width] = b
        disconnectWires(start, a, instructions)
        disconnectWires(start, b, instructions)

        for (idx in 1..<width) {
            val idxId = wires[idx]
            val adj = idx + width - 1
            val adjId = wires[adj]
            val idxIdEdges = instructions.getValue(idxId)
            val adjIdEdges = instructions.getValue(adjId)
            val commonId = idxIdEdges.first { it in adjIdEdges }
            val idxIdRemainder = idxIdEdges.firstOrNull { it != commonId }
            wires[idx + width] = commonId
            disconnectWires(idxId, commonId, instructions)
            disconnectWires(adjId, commonId, instructions)
            if (idxIdRemainder != null) {
                wires[idx + 1] = idxIdRemainder
                disconnectWires(idxId, idxIdRemainder, instructions)
            }
        }

        for (idx in width..<wires.size - width) {
            val idxId = wires[idx]
            val belowId = instructions.getValue(idxId)[0]
            wires[idx + width] = belowId
            disconnectWires(idxId, belowId, instructions)
            if (idx % width != 0) {
                val adjId = wires[idx + width - 1]
                disconnectWires(belowId, adjId, instructions)
            }
        }
        wires
    }

    private fun disconnectWires(a: Int, b: Int, instructions: Map<Int, MutableList<Int>>) {
        val disconnect = { x: Int, y: Int ->
            val edges = instructions.getValue(x)
            val idx = edges.indexOfFirst { it == y }
            edges.removeAt(idx)
            Unit
        }
        disconnect(a, b)
        disconnect(b, a)
    }

    override fun part1() = wires[wires.size / 2]

    override fun part2(): String {
        val width = sqrt(wires.size.toFloat()).toInt()
        var wires = wires.toGrid(width)
        val id1 = Coord(47, 30)
        val id2 = Coord(29, 59)
        val id3 = Coord (56, 35)
        val toFind = 2026

        val oneTwo = id2 - id1
        val oneThree = id3 - id1

        val rotations = arrayOf(
            Grid<Int>::rotate90,
            Grid<Int>::rotate90,
            Grid<Int>::rotate90,
            Grid<Int>::flipX,
            Grid<Int>::rotate90,
            Grid<Int>::rotate90,
            Grid<Int>::rotate90,
        )

        val pos2026: (Grid<Int>) -> Coord? = check@{ wires: Grid<Int> ->
            val id1Pos = wires.coordOfElement(1)
            val id2Pos = id1Pos + oneTwo
            val idAtPos2 = wires.getOrNull(id2Pos) ?: return@check null
            if (idAtPos2 == 2) {
                val id3Pos = id1Pos + oneThree
                val idAtPos3 = wires.getOrNull(id3Pos) ?: return@check null
                if (idAtPos3 == 3) {
                    val offset = id1 - id1Pos
                    val twentyTwentySix = wires.coordOfElement(toFind)
                    return@check twentyTwentySix + offset
                }
            }
            null
        }

        val ans = pos2026(wires)
        if (ans != null) return "${ans.x},${ans.y}"
        for (rotation in rotations) {
            wires = rotation(wires)
            (val x, val y) = pos2026(wires) ?: continue
            return "$x,$y"
        }
        error("Unreachable")
    }
}

fun main() = Day.runDay(Y26D06::class)

//    Class creation: 22ms
//    Part 1: 1245 (1ms)
//    Part 2: 39,40 (7ms)
//    Total time: 31ms