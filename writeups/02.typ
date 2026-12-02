// Day 2 writeup. Build it with `cargo writeup 2`, or keep
// `cargo writeup 2 --watch` running while you write.
#import "lib.typ": *

#let day = 2

#show: writeup.with(
  day: day,
  title: [Fulminating Farmland],
  subtitle: [Walk the color wheel with a fold, then count colors and pick the longest route.],
)

= The puzzle <sec:puzzle>

The input is a single line of color letters: `r`, `o`, `y`, `g`, `b` and `v`, the six colors of the wheel in order. You start on red and can only move forward, so going from one color to the next costs however many steps forward it is, wrapping from violet back to red. Landing on the color you are already on costs a full lap of 6.

Part one wants the total distance of the route as written. Part two lets you reorder the colors and wants the biggest total you can make.

= Part one <sec:part-one>

The colors become an enum whose discriminants are their positions on the wheel, so the distance between two of them is arithmetic:

#item(day, "Color") <lst:color>

```rs
fn distance(&self, to: &Color) -> u64 {
    let (a, b) = (self.to_owned() as u64, to.to_owned() as u64);
    if b > a { b - a } else { 6 - a + b }
}
```

If `to` is ahead of `from` it is just `b - a`. Otherwise the walk wraps past violet: $6 - a$ steps back to red, then $b$ more. When `a == b` that is exactly 6, the full lap, with no special case needed.

The route itself is a running sum where every step needs the color before it. That is what `fold` is for (I got some practice with it today):

#item(day, "part_one") <lst:part-one>

`fold` takes a starting accumulator and a closure `|acc, item| -> new_acc`, and threads the accumulator through every item of the iterator. Here the accumulator is a tuple `(distance, from)`:

- `(0u64, Red)`: no distance yet, and we start on red.
- each step adds `from.distance(&to)` and makes `to` the new `from`.
- at the end the last color is no longer needed, so `let (distance, _) = …` throws it away.

Carrying the previous element inside the accumulator is the neat bit: no `prev` variable outside a `for` loop, no `windows(2)` (which would also miss the first step from red).

One pass, so $O(n)$ time and $O(1)$ space for $n$ colors.

= Part two <sec:part-two>

Once the order is free, only how many of each color there are matters. That is the day 1 counter again: six colors, so an array of six counters indexed by the enum's discriminant, filled in one pass.

Then the question is which order makes the longest walk. Two observations:

- The biggest single step is to the *same* color: a full lap, 6. So all copies of a color go together, and every copy after the first adds 6.
- Between *different* colors the best you can do is 5: the color one *behind* you, which you can only reach by going almost all the way around.

So the longest route visits the colors going backwards around the wheel, each one 5 steps from the last. Starting on red, the first block is red itself (6 per copy), and the color one behind red is violet, because the wheel wraps around. Then blue, green, yellow and orange. That is where the odd-looking order comes from:

#item(day, "ORDER") <lst:order>

Colors that don't appear are filtered out, just like the unused IDs on day 1, and the same `fold` walks what is left. Instead of stepping one color at a time it takes a whole block per step: the distance to reach the color, plus `6` for every repeat.

#item(day, "part_two") <lst:part-two>

Counting is $O(n)$, and the fold is over at most six colors, so $O(n)$ time and $O(1)$ space.

= What I learned <sec:learned>

I got some exercise with `fold` and with the counters technique from day 1.

// The solution, without the runner and tests every day shares, as an appendix.
#show: appendix
= Full solution <sec:full>

#solution(day)
