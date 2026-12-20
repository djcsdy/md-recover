# LVM Metadata Parser

This parser is designed to be compatible with the upstream LVM metadata parser
when parsing on-disk metadata.

It is incompatible with "ordinary parsing", which is when upstream LVM parses
metadata from an ordinary file on a filesystem. Upstream LVM treats duplicate
nodes differently depending on whether it is parsing on-disk metadata or
parsing an ordinary file. This use case is out of scope for our parser.

Our implementation has the following specific differences compared to the
parser in LVM v2.03.42. Some affect only malformed or unusual input; others
change the parsed tree or values. In practice our implementation should still be
compatible with upstream LVM when parsing on-disk metadata.

## Empty Input

We accept input that is empty or that consists only of whitespace and comments.
The resulting output is an empty tree. The upstream parser rejects both cases
because it requires at least one node. In practice, an empty tree is
semantically invalid metadata, so we will reject it outside the parser, so our
behaviour is compatible.

## Unterminated Quotes

If the upstream parser reaches EOF (or a NUL byte) before a quoted token is
closed, it can still accept the token when at least one byte follows the opening
quote. It does not add a closing quote: it strips the first and last bytes of
the token, so `x="abc` produces the value `ab`, and `x='a` produces an empty
string. The surrounding syntax must still be complete, which in practice means
the value is the final entry at the top level. An unterminated quote inside a
section consumes its closing brace and causes the section to fail.

We reject unterminated quotes. This upstream behavior appears unintentional and
applies only to malformed input, so it is not a compatibility concern for
machine-generated on-disk metadata.

## Arrays

We allow commas to be omitted between scalar values whenever the local parser
can distinguish the values. For example, `[1 2]` is accepted locally, but
upstream rejects it: after the first value, its tokenizer only recognizes
another unquoted value after a comma. Upstream does allow a comma to be omitted
before a quoted value, so `[1 "two"]` is accepted there. Both parsers accept
trailing commas. Our parser is more permissive than the upstream LVM parser, so
our behaviour is compatible.

## Duplicate nodes

Our implementation stores each name once in a `HashMap`. Repeated assignments
keep the first value, and repeated sections merge their children.

When parsing on-disk metadata, the upstream LVM parser instead retains duplicate
sibling nodes. During lookup, upstream finds the first matching node.

For example, after `a { b = 1 } a { c = 2 }`, our parser returns a single
section `a` that contains both children, whereas upstream on-disk lookup of
`a/c` finds only the first `a` node and therefore cannot find `c`.

Our parser cannot represent duplicate siblings or preserve their order, but in
practice, on-disk metadata is machine-generated and doesn't contain duplicates,
so our parser should be compatible.

When parsing ordinary files, the upstream parser merges repeated sections, but
replaces earlier assignments with later values. Thus `a = 1 a = 2` leaves `1`
in our parser but `2` in an upstream ordinary-file parse. For this reason our
parser is not compatible with the upstream parser when parsing ordinary files.

## Empty Keys

We accept an empty quoted key, such as `"" = 1`. Upstream rejects empty keys.

Our parser is more permissive than upstream, so our behaviour is compatible.

## Strings and Keys

The upstream LVM parser does not take character encoding into account in any
meaningful sense. It simply consumes input one byte at a time, and represents
strings internally as `char *`, which does not have any particular character
encoding. In practice, the upstream internal representation of strings uses
whatever character encoding happened to be used in the original metadata.

We represent strings using the rust `String` type, which is defined as UTF-8.
Therefore, when parsing byte slices, we must make an explicit choice about what
character encoding the input is assumed to be in. We assume that the input is
ISO 8859-1. In other words, the bytes `0`—`0xff` are interpreted as the Unicode
code points `U+0000` through `U+00FF`. This is arguably not strictly correct,
but it ensures that all possible sequences of bytes are representable in our
internal representation. In practice, we treat Strings as opaque sequences of
bytes, so our behaviour should be compatible with upstream LVM when parsing
on-disk metadata.

It is also possible to apply our parser to `String` input, in which case the
input is UTF-8 by definition. Our parser will convert the `String` input to
UTF-8 bytes, and then incorrectly reinterpret those bytes as ISO 8859-1. In
practice we don't apply the parser to `String` input in this project.

## Floats

We store floating-point values as `f64`, while upstream converts them to a C
`float` (normally 32-bit). Values such as `1.1` therefore have different
precision. Our parser can also accept values outside the range of `strtod` as
infinity or zero, while upstream rejects conversions that report a range error.

Our parser is more permissive than upstream, and floating-point numbers are by
definition inexact, so our behaviour should be compatible.

## Integers

Our parser and the upstream LVM parser both represent integers as 64-bit signed
integers (`i64` or equivalent). We also accept integer literals that would
overflow `i64`. We represent these as `MetadataValue::IntegerOverflow`.

The upstream LVM parser has a special case where a key named `creation_time`
is allowed to overflow, and the overflowing value is replaced by `1527120000`.
In all other cases, the upstream LVM parser rejects overflowing integers.

The upstream LVM parser has an edge case where it is possible for the integer
parser to consume input beyond the integer token. In this case the upstream
parser will reject the input as invalid, whereas it is possible that our parser
will treat the input as valid. For example, our parser accepts `x=0x1=2` as
equivalent to `x=0 x1=2`, whereas the upstream parser will parse `0x1` as an
integer, but then reject the input because the parsed integer did not match the
token boundaries.

Our parser is more permissive than upstream, so it is broadly compatible.

In the special case of an overflowing `creation_time` our behaviour is
different, but it would be trivial to match the behaviour of upstream LVM by
applying the special-case fix in a layer outside the parser. In practice we
don't care about the value of `creation_time` anyway.