# Multiprecision and verification

## Learning objective

Build arithmetic beyond a single register and test edge cases.

## Concept and reasoning

Represent a nonnegative integer as little-endian base-256 limbs. Addition processes the low limb first, forwarding carry. Each step satisfies a+b+carry = output + 256*new_carry. Induction over positions establishes the whole result. Real implementations choose larger limbs and may use an add-with-carry instruction.

## Why this exists, when to use it, and alternatives

Use this approach for cryptography, exact arithmetic and hardware modeling when native width is insufficient. Unlike arbitrary-precision library calls, implementing limbs exposes invariants and timing costs; production cryptographic code should use audited constant-time libraries.

## Original worked code example

~~~python
def add_limbs(a,b):
    out=[]; carry=0
    for i in range(max(len(a),len(b))):
        t=(a[i] if i<len(a) else 0)+(b[i] if i<len(b) else 0)+carry
        out.append(t&255); carry=t>>8
    if carry: out.append(carry)
    return out
assert add_limbs([255,255],[1])==[0,0,1]
~~~

Trace the inputs, intermediate states and output by hand. Assertions, where present, describe expected behavior; they are not a report of a completed test run.

## Exam practice

**Question:** What tests cover the carry chain?

**Answer:** All-zero inputs, maximum limbs, different lengths, and a carry crossing every limb.

## Further reading

[Book reference and table of contents](https://www.pearson.com/en-us/subject-catalog/p/hackers-delight/P200000000672/9780321842688?tab=table-of-contents).
