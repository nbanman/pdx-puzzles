package org.gristle.pdxpuzzles.advent.y2026

import org.gristle.pdxpuzzles.advent.utilities.Day
import org.gristle.pdxpuzzles.utilities.objects.toGrid
import kotlin.math.min

class Y26D03(input: String) : Day {
    private val map = input.toGrid { it == '#' }

    private fun solve(squares: (Int, Int) -> Int): Int {
        var count = 0
        for (y in 0 until map.height) {
            for (x in 0 until map.width) {
                if (map[x, y]) {
                    count += squares(x, y)
                }
            }
        }
        return count
    }

    override fun part1(): Int {
        val squares: (Int, Int) -> Int = { x, y ->
            var count = 0
            val maxDistance = min(
                map.width - 1 - x,
                map.height - 1 - y,
            )
            for (distance in 1..maxDistance) {
                if (map[x + distance, y]
                    && map[x, y + distance]
                    && map[x + distance, y + distance])
                {
                    count++
                }
            }
            count
        }
        return solve(squares)
    }

    override fun part2(): Int {
        val squares: (Int, Int) -> Int = { x, y ->
            var count = 0
            for (a in 1 until map.width - x) {
                val trX = x + a
                if (trX < 0) continue
                for (b in 0 until map.height - y) {
                    val trY = y + b
                    if (trY < 0 || trY >= map.height) continue
                    if (map[trX, trY]) {
                        val brX = trX - b
                        if (brX < 0 || brX >= map.width) continue
                        val brY = trY + a
                        if (brY < 0 || brY >= map.height) continue
                        if (map[brX, brY]) {
                            val blX = brX - a
                            if (blX < 0 || blX >= map.width) continue
                            val blY = brY - b
                            if (blY < 0 || blY >= map.height) continue
                            if (map[blX, blY]) {
                                count++
                            }
                        }
                    }
                }
            }
            count
        }
        return solve(squares)
    }
}

fun main() = Day.runDay(Y26D03::class)

//    Class creation: 6ms
//    Part 1: 277 (4ms)
//    Part 2: 1103 (30ms)
//    Total time: 41ms