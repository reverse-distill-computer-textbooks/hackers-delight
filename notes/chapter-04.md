# Integer division and rounding

## Learning objective

Choose arithmetic transformations with correct rounding semantics.

## Concept and reasoning

For nonnegative integers division by 2^k is a right shift and its remainder is the bottom k bits. For other divisors a compiler may use a reciprocal multiply and correction, but the proof depends on width and rounding. Signed division truncating toward zero differs from floor division for negative inputs. A transformation valid on nonnegative values may fail for negative values.

## Why this exists, when to use it, and alternatives

Use ordinary division first; inspect compiler output and benchmark before replacing it. For fixed unsigned powers of two, masks make alignment and modulo behavior explicit. Avoid the common error of using a shift as signed division without proving rounding.

## Original worked code example

~~~python
def divmod_pow2(x,k):
    assert x>=0 and k>=0
    return x>>k, x&((1<<k)-1)
for x in range(100):
    for k in range(6):
        assert divmod_pow2(x,k)==divmod(x,1<<k)
~~~

Trace the inputs, intermediate states and output by hand. Assertions, where present, describe expected behavior; they are not a report of a completed test run.

## Exam practice

**Question:** Why is -3 >> 1 not necessarily equivalent to C signed division by 2?

**Answer:** Arithmetic shifting rounds toward negative infinity; C signed division rounds toward zero.

## Further reading

[Book reference and table of contents](https://www.pearson.com/en-us/subject-catalog/p/hackers-delight/P200000000672/9780321842688?tab=table-of-contents).
