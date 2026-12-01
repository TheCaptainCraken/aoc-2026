// Day 1 writeup. Build it with `cargo writeup 1`, or keep
// `cargo writeup 1 --watch` running while you write.
#import "lib.typ": *

#let day = 1

#show: writeup.with(
  day: day,
  title: [Dusty Shed],
  subtitle: [Count every ID once and then sort the counts.],
)
= The puzzle <sec:puzzle>

The input is one ID per line, each below 1000. Part one wants the product of the three most frequent IDs, part two the product of the three least frequent _among those that appear_.

Funnily enough I am about to make a presentation on this very topic in a couple of weeks!

= Part one <sec:part-one>

Since every ID is below 1000, an array of a thousand counters replaces a hash map.
One pass fills it, then the IDs are sorted by count, highest first via `Reverse`, and the first three are multiplied.

#item(day, "part_one") <lst:part-one>

The tricky bit is this line:
```rs
ids.sort_by_key(|&id| Reverse(counts[id as usize]));
```

Let's break it down. The goal is the list of IDs ordered by how many times each one appears (stored in `counts`), most frequent first.

`ids` holds every possible ID, `0..1000`. A plain `ids.sort()` would order them by the IDs themselves. `sort_by_key` takes a closure that turns each element into a _key_ and orders the elements by their keys instead:

- `|&id|`: `sort_by_key` hands the closure a shared reference to each element.
- `counts[id as usize]`: how many times `id` appears.
- `Reverse(…)`: `sort_by_key` puts small keys first. `std::cmp::Reverse` is a cool little wrapper struct that flips the comparison of whatever it holds, so `Reverse(7) > Reverse(15)`.

The pass is $O(n)$ for $n$ lines and the sort $O(K log K)$ for $K = 1000$ possible IDs, so $O(n + K log K)$ time and $O(K)$ space.

= Part two <sec:part-two>

Same trick BUT ascending sort.

The catch is some of the possible IDs may never appear: with a count of zero they would sort first, so @lst:part-two drops them before sorting using a filter.

#item(day, "part_two") <lst:part-two>

= Results <sec:results>

#results(day)

= What I learned <sec:learned>

- `std::cmp::Reverse` turns an ascending sort key into a descending one without a custom comparator. (super handy)

// The solution, without the runner and tests every day shares, as an appendix.
#show: appendix
= Full solution <sec:full>

#solution(day)
