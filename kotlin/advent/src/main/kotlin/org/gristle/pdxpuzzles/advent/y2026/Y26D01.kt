package org.gristle.pdxpuzzles.advent.y2026

import org.gristle.pdxpuzzles.advent.utilities.Day
import org.gristle.pdxpuzzles.utilities.parsing.getInts

class Y26D01(input: String) : Day {

    private val ids: List<Int> = let {
        val distribution = IntArray(1000)
        for (id in input.getInts()) {
            distribution[id] += 1
        }
        distribution
            .withIndex()
            .filter { (_, count) -> count > 0 }
            .sortedBy { (_, count) -> count }
            .map { (id, _) -> id }
    }

    override fun part1() = ids.takeLast(3).reduce { acc, i -> acc * i }
    override fun part2() = ids.take(3).reduce { acc, i -> acc * i }
}

fun main() = Day.runDay(Y26D01::class)

//    Class creation: 6ms
//    Part 1: 165807936 (1ms)
//    Part 2: 302342992 (2ms)
//    Total time: 9ms