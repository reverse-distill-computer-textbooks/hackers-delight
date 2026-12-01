# Fixed-width arithmetic

## Learning objective

Understand the difference between mathematical integers and machine words.

## Concept and reasoning

An unsigned w-bit word represents residues modulo 2^w. Addition and subtraction wrap, so algebra over these residues is legitimate; signed overflow in C is not. In two's complement, a negative signed value has the same bits as its unsigned residue. For example, 8-bit 250 + 10 becomes 4. Carry is a statement about unsigned arithmetic; signed overflow concerns whether the exact signed result is representable.

## Why this exists, when to use it, and alternatives

Use explicit-width unsigned arithmetic when a protocol, instruction model or hash specifies wrapping. Prefer checked arithmetic for sizes and financial quantities. Unlike an unbounded integer, a machine word needs a width and an overflow policy.

## Original worked code example

~~~python
def add8(a,b):
    total = a+b
    return total & 255, total > 255
assert add8(250,10)==(4,True)
assert add8(127,1)==(128,False)
~~~

Trace the inputs, intermediate states and output by hand. Assertions, where present, describe expected behavior; they are not a report of a completed test run.

## Exam practice

**Question:** Why is 127 + 1 signed overflow in eight bits but not an unsigned carry?

**Answer:** Unsigned 128 fits in eight bits; signed 128 is outside [-128,127].

## Further reading

[Book reference and table of contents](https://www.pearson.com/en-us/subject-catalog/p/hackers-delight/P200000000672/9780321842688?tab=table-of-contents).
