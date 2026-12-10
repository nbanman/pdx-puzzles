package org.gristle.pdxpuzzles.advent.y2026

import org.gristle.pdxpuzzles.advent.utilities.Day
import org.gristle.pdxpuzzles.utilities.combinatorics.getCombinations
import org.gristle.pdxpuzzles.utilities.objects.Coord

class Y26D07(input: String) : Day {

    sealed interface Equation {
        class Offset(val offset: Coord, val id: String) : Equation {
            override fun toString(): String {
                return "O: ${id.value()} + $offset"
            }
        }
        class Between(val a: String, val c: String) : Equation {
            override fun toString(): String {
                return "B: (${a.value()} + ${c.value()}) / 2"
            }
        }
        class Extend(val start: String, val crux: String) : Equation {
            override fun toString(): String {
                return "E: 2 * ${crux.value()} - ${start.value()}"
            }
        }

        fun getPosOrNull(locations: Map<String, Coord>): Coord? {
            return when (this) {
                is Offset -> locations[id]?.plus(offset)
                is Between -> locations[a]?.plusOrNull(locations[c])?.div(2)
                is Extend -> locations[crux]
                    ?.times(2)
                    ?.minusOrNull(locations[start])
            }
        }
        fun asString(locations: Map<String, Coord>) = when (this) {
            is Offset -> {
                "O: $id - ${offset.unaryMinus()}"
            }
            is Between -> "Between"
            is Extend -> {
                val bree = locations[crux]?.let { (it * 2).toString() } ?: "2 * $crux"
                val offset = locations[start]?.let { it.toString() } ?: start
                "E: $bree - $offset"
            }
        }

        companion object {
            val ids = mutableMapOf<String, Int>()
            val coords = mutableMapOf<Coord, String>()
            val locations = mutableMapOf<Int, Coord>()
            private fun Coord.plusOrNull(other: Coord?): Coord? = other?.plus(this)
            private fun Coord.minusOrNull(other: Coord?): Coord? = other?.let { this - it }
            private fun String.value(): String = locations[ids.getValue(this)]?.toString() ?: this
        }
    }

    init {
        val equations = mutableMapOf<String, MutableList<Equation>>()

        for (line in input.lines()) {
            val s = line.split(' ', ',')
            val stringId = s[0]
            if (s.size == 5) {
                if ()
                Equation.locations[stringId] = Coord(s[3].toInt(), s[4].toInt())
            } else if (s[2] == "between") {
                val a = s[3]
                val c = s[5]

                val between = Equation.Between(a, c)
                equations.getOrPut(stringId) { mutableListOf() }.add(between)

                val extendA = Equation.Extend(c, stringId)
                equations.getOrPut(a) { mutableListOf() }.add(extendA)

                val extendC = Equation.Extend(a, stringId)
                equations.getOrPut(c) { mutableListOf() }.add(extendC)
            } else {
                val offset = Coord(s[2].toInt(), s[3].toInt())
//                offsets.add(offset)
                val other = s[5]

                val offsetId = Equation.Offset(offset, other)
                equations.getOrPut(stringId) { mutableListOf() }.add(offsetId)

                val offsetOther = Equation.Offset(-offset, stringId)
                equations.getOrPut(other) { mutableListOf() }.add(offsetOther)
            }
        }

        for (overlappingId in Equation.locations.keys.intersect(equations.keys)) {
            equations.remove(overlappingId)
        }

        val test: List<Pair<String, List<List<Equation.Offset>>>> = equations
            .map { [k, e] -> k to e.filterIsInstance<Equation.Offset>() }
            .filter { [k, e] -> e.size > 1 }
            .map { [k, offsets] -> k to offsets.getCombinations(2) }

        for ((id, combos) in test) {
            for ([a, b] in combos) {
                if (a.offset == b.offset) {

                }
            }
        }

        do {
            var changed = false
            for (equationId in equations.keys.toList()) {
                 for (equation in equations[equationId] ?: emptyList<Equation>()) {
                    equation.getPosOrNull(Equation.locations)?.let { pos ->
                        Equation.locations[equationId] = pos
                        equations.remove(equationId)
                        changed = true
                        break
                    }
                }
            }
        } while (changed)
        println("All done!")
    }

    override fun part1(): String = Equation.locations.getValue("SHOVEL").let { (x, y) -> "$x,$y" }
    override fun part2(): String = Equation.locations.getValue("X").let { (x, y) -> "$x,$y" }
}
// three scenarios:
// 1. a = b + o, c = b + o => a = c => b = a - o, b = c - o, already handled!
// 2. a = b + o, a = d + o => b = d
// 3. a = b + o, a = c + o2 => b = c + o2 - o1, c = b + o1 - o2

// Scenario 3
// A is +2,+1 from C -> A = C + (2, 1)
// A is -2,-2 from D -> A = D + (-2, -2)
// If A is (3, 3), C is (1, 2) and D is (5, 5)
// C = D + (-2, -2) - (2, 1) -> (1, 2) = (5, 5) + (-4, -3) check
// D = C + (2, 1) - (-2, -2) -> (5, 5) = (1, 2) + (4, 3) check

// so I want a way to collapse different strings to mean the same thing, once equality is made

fun main() = Day.runDay(Y26D07::class)

@Suppress("unused")
private val test = listOf("""A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
""")