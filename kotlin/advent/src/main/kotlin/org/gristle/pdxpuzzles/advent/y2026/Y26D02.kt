package org.gristle.pdxpuzzles.advent.y2026

import org.gristle.pdxpuzzles.advent.utilities.Day

class Y26D02(input: String) : Day {

    private val colors = input.map {
        when (it) {
            'r' -> 0
            'o' -> 1
            'y' -> 2
            'g' -> 3
            'b' -> 4
            'v' -> 5
            else -> error("unknown char: $it")
        }
    }

    private fun dist(start: Int, end: Int): Int {
        return if (end > start) {
            end - start
        } else {
            6 - start + end
        }
    }

    private fun next(start: Int, distribution: IntArray): Int? {
        val n = start + distribution.size
        return distribution.indices
            .map { (n - it) % distribution.size }
            .firstOrNull { distribution[it] != 0 }
    }

    override fun part1() = (sequenceOf(0) + colors.asSequence())
        .windowed(2) { (start, end) -> dist(start, end) }
        .sum()

    override fun part2(): Int {
        val distribution = IntArray(6)
        for (color in colors) {
            distribution[color] += 1
        }
        var start = 0
        var distance = 0
        var current = next(start, distribution)
        while (current != null) {
            distance += dist(start, current) + 6 * (distribution[current] - 1).coerceAtLeast(0)
            distribution[current] = 0
            start = current
            current = next(start, distribution)
        }

        return distance
    }
}

fun main() = Day.runDay(Y26D02::class)

//    Class creation: 1ms
//    Part 1: 3645 (5ms)
//    Part 2: 5887 (3ms)
//    Total time: 10ms
