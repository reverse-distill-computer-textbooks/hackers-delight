# Counting and locating bits

## Learning objective

Distinguish population count from bit position.

## Concept and reasoning

Each bit in a bitset represents a Boolean property. Counting set bits measures cardinality; locating the lowest set bit identifies the next active item. Subtracting one changes trailing zeroes to ones and clears the lowest one. AND with the original therefore deletes exactly one set bit. Repeating gives a count in time proportional to the number of ones.

## Why this exists, when to use it, and alternatives

Use sparse bit iteration for sparse active sets. On dense sets, native population-count instructions or vectorized bitset operations are usually preferable. A naive scan costs w iterations even if the word is zero.

## Original worked code example

~~~python
def pop(x):
    assert x >= 0
    n=0
    while x:
        x &= x-1
        n+=1
    return n
assert pop(0)==0
assert pop(0b101100)==3
assert all(pop(x)==x.bit_count() for x in range(256))
~~~

Trace the inputs, intermediate states and output by hand. Assertions, where present, describe expected behavior; they are not a report of a completed test run.

## Exam practice

**Question:** How many iterations for 0x80000000 and 0xffffffff?

**Answer:** One and 32 respectively; the loop count is the Hamming weight.

## Further reading

[Book reference and table of contents](https://www.pearson.com/en-us/subject-catalog/p/hackers-delight/P200000000672/9780321842688?tab=table-of-contents).
