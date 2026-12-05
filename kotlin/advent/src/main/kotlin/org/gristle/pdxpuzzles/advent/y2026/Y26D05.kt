package org.gristle.pdxpuzzles.advent.y2026

import org.gristle.pdxpuzzles.advent.utilities.Day

class Y26D05(input: String) : Day {
    sealed interface Button {
        fun operate(value: Int): Int

        data class Digit(val digit: Int) : Button {
            override fun operate(value: Int) = value * 10 + digit
        }
        data class Mul(val digit: Int) : Button {
            override fun operate(value: Int) = value * digit
        }
        data class Div(val digit: Int) : Button {
            override fun operate(value: Int) = value / digit
        }
        data class Replace(val from: Int, val to: Int) : Button {
            override fun operate(value: Int): Int {
                return if (value == 0 && from == 0) {
                    to
                } else {
                    var value = value
                    var replaced = 0
                    var place = 1
                    while (value != 0) {
                        var next = value % 10
                        if (next == from) next = to
                        value /= 10
                        replaced += next * place
                        place *= 10
                    }
                    replaced
                }
            }
        }
        data object Octal : Button {
            override fun operate(value: Int): Int {
                var value = value
                var octal = 0
                var place = 1
                while (value != 0) {
                    octal += place * (value % 8)
                    place *= 10
                    value /= 8
                }
                return octal
            }
        }

        data object Bksp : Button {
            override fun operate(value: Int) = value / 10
        }

        companion object {
            fun from(s: String): Button {
                return when (val d = s[1]) {
                    'o' -> Octal
                    'b' -> Bksp
                    '*' -> Mul(s[2] - '0')
                    '/' -> Div(s[2] - '0')
                    else -> {
                        if (s.length == 3) {
                            Digit(d - '0')
                        } else {
                            Replace(d - '0', s[4] - '0')
                        }
                    }
                }
            }
        }
    }

    fun solve(buttons: List<Button>, limit: Int? = null): Int {
        val visited = BooleanArray(10_000)
        visited[0] = true

        var next = mutableListOf<Int>()
        var todo = mutableListOf<Int>()
        todo.add(0)
        var depth = 0
        while (depth != limit && todo.isNotEmpty()) {
            for (value in todo) {
                for (button in buttons) {
                    val newValue = button.operate(value)
                    if (newValue < 10_000 && !visited[newValue]) {
                        visited[newValue] = true
                        next.add(newValue)
                    }
                }
            }
            depth += 1
            todo.clear()
            todo = next.also { next = todo }
        }
        return visited.withIndex().filter { it.value }.sumOf { it.index }
    }

    private val buttons = input.split(' ').map(Button::from)

    override fun part1() = solve(buttons, 3)
    override fun part2() = solve(buttons)
}

fun main() = Day.runDay(Y26D05::class)

//    Class creation: 9ms
//    Part 1: 22743 (3ms)
//    Part 2: 42939414 (8ms)
//    Total time: 21ms
