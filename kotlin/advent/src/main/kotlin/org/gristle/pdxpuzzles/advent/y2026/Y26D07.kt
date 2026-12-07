package org.gristle.pdxpuzzles.advent.y2026

import org.gristle.pdxpuzzles.advent.utilities.Day
import org.gristle.pdxpuzzles.utilities.objects.Coord

class Y26D07(val input: String) : Day {
    sealed interface Location {
        fun getPos(locations: Map<String, Location>, verbose: String? = null): Coord

        class Pos(val pos: Coord) : Location {
            override fun getPos(locations: Map<String, Location>, verbose: String?): Coord {
                verbose?.let { println("$it: $pos") }
                return pos
            }
        }
        class Offset(val offset: Coord, val location: String) : Location {
            override fun getPos(locations: Map<String, Location>, verbose: String?): Coord {
                val downstream = if (verbose == null) {
                    null
                } else {
                    location
                }
                val pos = locations.getValue(location).getPos(locations, downstream) + offset
                verbose?.let { println("$it: $pos") }
                return pos
            }
        }
        class Between(val a: String, val b: String) : Location {
            override fun getPos(locations: Map<String, Location>, verbose: String?): Coord {
                val aDownstream = if (verbose == null) null else a
                val bDownstream = if (verbose == null) null else b
                val aPos = locations.getValue(a).getPos(locations, aDownstream)
                val bPos = locations.getValue(b).getPos(locations, bDownstream)
                val pos = (aPos + bPos) / 2
                verbose?.let { println("$it: $pos") }
                return pos
            }
        }

        companion object {
            fun from(s: String): Pair<String, Location> {
                val split = s.split(' ', ',')
                val id = split[0]
                return if (split.size == 5) {
                    id to Pos(Coord(split[3].toInt(), split[4].toInt()))
                } else if (split[2] == "between") {
                    id to Between(split[3], split[5])
                } else {
                    id to Offset(Coord(split[2].toInt(), split[3].toInt()), split[5])
                }
            }
        }
    }

    private val locations = input.lines().associate(Location::from)

    override fun part1(): String = locations
        .getValue("SHOVEL")
        .getPos(locations)
        .let { (x, y) ->
            "$x,$y"
        }
    // things I may need:
    // one: be able to create a location not from a definition line, but by
    // reference.
    // two: some kind of multipass where I don't need to solve everything in one go
    // three: inverted operations. ie, if I have midpoint and another point, calculate the other end,
    // if i have offset and pos C is 3,2 from D is same as D is -3,-2 from C
    // looks like some locations are defined 2-3 times
    override fun part2() = locations
        .getValue("X")
        .getPos(locations)
        .let { (x, y) ->
            "$x,$y"
        }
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