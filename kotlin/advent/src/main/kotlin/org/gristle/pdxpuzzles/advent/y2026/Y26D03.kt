package org.gristle.pdxpuzzles.advent.y2026

import org.gristle.pdxpuzzles.advent.utilities.Day
import org.gristle.pdxpuzzles.utilities.objects.Coord
import org.gristle.pdxpuzzles.utilities.objects.StringGrid
import org.gristle.pdxpuzzles.utilities.objects.toCoord

class Y26D03(input: String) : Day {
    private val map = StringGrid(input)
    private val one: Int
    private val two: Int = let {
        val isTree = { pos: Coord -> pos in map && map[pos] == '#' }
        val trees = map.string.indices
            .filter { map.string[it] == '#' }
            .map { it.toCoord(map.width + 1) }

        var oneCount = 0
        var twoCount = 0

        for ((i, first) in trees.withIndex()) {
            for (second in trees.drop(i + 1)) {
                if (first.x < second.x) {
                    val orthogonal = (second - first).clockwise()
                    val square = isTree(first + orthogonal) && isTree(second + orthogonal)
                    if (square) {
                        twoCount++
                        if (first.y == second.y) {
                            oneCount++
                        }
                    }
                }
            }
        }
        one = oneCount
        twoCount
    }

    override fun part1() = one

    override fun part2() = two
}

fun main() = Day.runDay(Y26D03::class)

//    Class creation: 33ms
//    Part 1: 277 (1ms)
//    Part 2: 1103 (5ms)
//    Total time: 40ms