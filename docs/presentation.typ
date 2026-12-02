#set document(title: "Assignment 1");

#set page(width: 16*2em, height: 9*2em);
#set page(margin: 2em);

#set page(numbering: "1")
#set page(number-align: right)

#let slide(body) = {
  pagebreak(weak: true);
  body
};

#slide(align(center + horizon, title()));

#slide(outline());

#slide([ = Parsing
  - Grammar
    // pest crate
  - No internal rewriting
    // <a>true -> [!a]false
  - User feedback
    // on mistakes:
    ```
    ```
])

#slide([ = Naive
  - Slow
    - rust types // Rust forced the clones of large data structures
    - to references // moving to references made things better
  - FixBitSet
    - Faster data structure // basically vec<bit>
    - SiMD // operations are on bit level
  - 4x speedup
])

#slide([ = Emerson-Lei
  
])

#slide([ = Tests
  - over 125 tests
  - output compared to mCRL2
  - test from assignment links
])
