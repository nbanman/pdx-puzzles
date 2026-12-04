package org.gristle.pdxpuzzles.advent.y2026

import org.gristle.pdxpuzzles.advent.utilities.Day

class Y26D04(private val input: String) : Day {
    fun minInstructions(barcode: String): Int = (1 until barcode.length)
        .firstOrNull { i ->
            for (idx in 0 until i) {
                var firstColor = '?'
                for (colorIdx in (idx until barcode.length) step i) {
                    val color = barcode[colorIdx]
                    if (color != '?') {
                        if (firstColor == '?') {
                            firstColor = color
                        } else if (color != firstColor) {
                            return@firstOrNull false
                        }
                    }
                }
            }
            true
        }
        ?: barcode.length

    override fun part1() = input.lines().sumOf { minInstructions(it) }

    override fun part2() = minInstructions(input.replace("\n", ""))
}

fun main() = Day.runDay(Y26D04::class)

//    Class creation: 1ms
//    Part 1: 8027 (6ms)
//    Part 2: 1696 (3ms)
//    Total time: 11ms