package org.gristle.pdxpuzzles.advent.y2026

import org.gristle.pdxpuzzles.advent.utilities.Day
import org.gristle.pdxpuzzles.utilities.math.gcd

class Y26D07(input: String) : Day {
    private class Bitset(val bits: LongArray) {
        fun set(offset: Int, bit: Boolean) {
            val index = offset / 64
            val word = bits[index]
            val mask = 1L shl (offset % 64)
            bits[index] = if (bit) word or mask else word and mask.inv()
        }

        fun union(other: Bitset): Bitset {
            val unionBits = LongArray(16) { i -> bits[i] or other.bits[i] }
            return Bitset(unionBits)
        }

        fun indicesOfSetBits(): Sequence<Int> = bits
            .asSequence()
            .withIndex()
            .flatMap { [wordIndex, word] ->
                generateSequence(word) { it ushr 1 }
                    .takeWhile { it != 0L }
                    .withIndex()
                    .filter { [_, word] -> word and 1L == 1L }
                    .map { [col] -> wordIndex * 64 + col }
            }
    }

    private val p1: String
    private val p2: String

    private val t = 0
    private val u = 1
    private val shovel = 2
    private val x = 3

    init {
        val indices = (sequenceOf("t", "u", "SHOVEL", "X") +
                input
                    .splitToSequence(' ', '\n')
                    .filter { it != "SHOVEL" && it != "X" }
                    .filter { it.all { c -> c.isUpperCase() }}
                    .distinct()
            ).withIndex()
            .associate { [v, k] -> k to v }

        val width = indices.size
        val height = input.lines().count()

        val colsToRows = List(width) { Bitset(LongArray(16)) }
        val rowsToCols = List(height) { Bitset(LongArray(16)) }

        val equations = List(height) { IntArray(width) }

        for ([row, line] in input.lines().withIndex()) {
            val populate = { col: Int, value: Int ->
                colsToRows[col].set(row, true)
                rowsToCols[row].set(col, true)
                equations[row][col] = value
            }
            val tokens = line.split(' ', ',')
            when (tokens[2]) {
                "at" -> {
                    populate(t, tokens[3].toInt())
                    populate(u, tokens[4].toInt())
                    populate(indices.getValue(tokens[0]), 1)
                }
                "between" -> {
                    populate(indices.getValue(tokens[3]), -1)
                    populate(indices.getValue(tokens[5]), -1)
                    populate(indices.getValue(tokens[0]), 2)
                }
                else -> {
                    populate(t, tokens[2].toInt())
                    populate(u, tokens[3].toInt())
                    populate(indices.getValue(tokens[5]), -1)
                    populate(indices.getValue(tokens[0]), 1)
                }
            }
        }

        val todo = BooleanArray(height) { true }
        var shovelRow = height
        var xRow = height

        for (pivotCol in 2..<width) {
            val pivotRow = colsToRows[pivotCol]
                .indicesOfSetBits()
                .firstOrNull { row -> todo[row] }
                ?: continue
            todo[pivotRow] = false

            val pivotCoefficient = equations[pivotRow][pivotCol]

            for (row in colsToRows[pivotCol]
                .indicesOfSetBits()
                .filter { todo[it] || it == shovelRow || it == xRow }
            )
            {
                val otherCoefficient = equations[row][pivotCol]
                val gcd = gcd(pivotCoefficient, otherCoefficient)
                val otherGcd = otherCoefficient / gcd
                val pivotGcd = pivotCoefficient / gcd

                for (col in rowsToCols[pivotRow]
                    .union(rowsToCols[row])
                    .indicesOfSetBits())
                {
                    val adjustedValue = pivotGcd * equations[row][col] - otherGcd * equations[pivotRow][col]
                    equations[row][col] = adjustedValue
                    colsToRows[col].set(row, adjustedValue != 0)
                    rowsToCols[row].set(col, adjustedValue != 0)
                }
            }
            when (pivotCol) {
                shovel -> shovelRow = pivotRow
                x -> xRow = pivotRow
            }
        }
        val getPos = { row: Int, col: Int ->
            val equation = equations[row]
            "${equation[t] / equation[col]},${equation[u] / equation[col]}"
        }

        p1 = getPos(shovelRow, shovel)
        p2 = getPos(xRow, x)
    }

    override fun part1(): String = p1
    override fun part2(): String = p2
}

fun main() = Day.runDay(Y26D07::class)

//    Class creation: 49ms
//    Part 1: 13156,13841 (1ms)
//    Part 2: 18726,13976 (2ms)
//    Total time: 53ms