# Masks and bit fields

## Learning objective

Read and modify packed representations without corrupting neighbors.

## Concept and reasoning

A mask selects a subset of bits. To insert a value into a field, clear that field first, mask the new value and shift it into position. A field at bit 3 of width 4 occupies bits 3 through 6. Clearing uses AND with the complement, while combining independent fields uses OR. Treat endianness as a separate byte-order concern.

## Why this exists, when to use it, and alternatives

Use packing for hardware registers, binary formats and bitsets; use named fields for ordinary application state. Unlike arithmetic addition, OR cannot introduce carries into neighboring fields. In C, validate widths and shift amounts before shifting.

## Original worked code example

~~~python
def set_field(word, value, offset, width):
    mask = ((1<<width)-1)<<offset
    return (word & ~mask) | ((value<<offset)&mask)
assert set_field(0xff,0,3,4)==0x87
assert set_field(0,9,3,4)==72
~~~

Trace the inputs, intermediate states and output by hand. Assertions, where present, describe expected behavior; they are not a report of a completed test run.

## Exam practice

**Question:** How would you extract the field without changing the original word?

**Answer:** Shift right by offset and AND with (1 << width) - 1.

## Further reading

[Book reference and table of contents](https://www.pearson.com/en-us/subject-catalog/p/hackers-delight/P200000000672/9780321842688?tab=table-of-contents).
