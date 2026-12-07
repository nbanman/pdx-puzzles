package org.gristle.pdxpuzzles.advent.y2026

import org.gristle.pdxpuzzles.advent.utilities.Day
import org.gristle.pdxpuzzles.utilities.objects.Coord

class Y26D07(input: String) : Day {

    sealed interface Equation {
        class Offset(val offset: Coord, val id: String) : Equation
        class Between(val a: String, val c: String) : Equation
        class Extend(val start: String, val crux: String) : Equation

        fun getPosOrNull(locations: Map<String, Coord>): Coord? {
            return when (this) {
                is Offset -> locations[id]?.plus(offset)
                is Between -> locations[a]?.plusOrNull(locations[c])?.div(2)
                is Extend -> locations[crux]
                    ?.times(2)
                    ?.minusOrNull(locations[start])
            }
        }

        companion object {
            private fun Coord.plusOrNull(other: Coord?): Coord? = other?.plus(this)
            private fun Coord.minusOrNull(other: Coord?): Coord? = other?.let { this - it }
        }
    }

    fun parse(input: String): Map<String, Coord> {
        val locations = mutableMapOf<String, Coord>()
        val equations = mutableMapOf<String, MutableList<Equation>>()
        val observers = mutableMapOf<String, MutableList<Equation>>()

        for (line in input.lines()) {
            val s = line.split(' ', ',')
            val id = s[0]
            if (s.size == 5) {
                locations[id] = Coord(s[3].toInt(), s[4].toInt())
            } else if (s[2] == "between") {
                val a = s[3]
                val c = s[5]

                val between = Equation.Between(a, c)
                equations.getOrPut(id) { mutableListOf() }.add(between)
                observers.getOrPut(a) { mutableListOf() }.add(between)
                observers.getOrPut(c) { mutableListOf() }.add(between)

                val extendA = Equation.Extend(c, id)
                equations.getOrPut(a) { mutableListOf() }.add(extendA)
                observers.getOrPut(id) { mutableListOf() }.add(extendA)
                observers.getOrPut(c) { mutableListOf() }.add(extendA)

                val extendC = Equation.Extend(a, id)
                equations.getOrPut(c) { mutableListOf() }.add(extendC)
                observers.getOrPut(id) { mutableListOf() }.add(extendC)
                observers.getOrPut(a) { mutableListOf() }.add(extendC)
            } else {
                val offset = Coord(s[2].toInt(), s[3].toInt())
                val other = s[5]

                val offsetId = Equation.Offset(offset, other)
                equations.getOrPut(id) { mutableListOf() }.add(offsetId)
                observers.getOrPut(other) { mutableListOf() }.add(offsetId)

                val offsetOther = Equation.Offset(-offset, id)
                equations.getOrPut(other) { mutableListOf() }.add(offsetOther)
                observers.getOrPut(id) { mutableListOf() }.add(offsetOther)
            }
        }

        do {
            var changed = false
            for (equationId in equations.keys.toList()) {
                for (equation in equations[equationId] ?: emptyList<Equation>()) {
                    equation.getPosOrNull(locations)
                }
            }
        } while (changed)
        return locations
    }

    val locations = parse(input)

    override fun part1(): String = locations.getValue("SHOVEL").let { (x, y) -> "$x,$y" }
    override fun part2(): String = locations.getValue("X").let { (x, y) -> "$x,$y" }
}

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