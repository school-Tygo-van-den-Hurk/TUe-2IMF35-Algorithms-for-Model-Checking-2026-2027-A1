#set document(title: "Practical Assignment I");

#let authors = yaml("authors.yaml");
#set document(author: authors.map(author => author.name));

#set page(margin: 2.5em);
#set page(numbering: "1 / 1");

#show link: it => underline(it);

#block(width: 100%, inset: (y: 1em), align(center, {
  let mkOrcid(id) = link("https://orcid.org/" + id, logo)
  text(size: 14pt, title());
  grid(
    inset: (top: 1em),
    columns: authors.len(),
    column-gutter: 2em,
    align: center + horizon,
    ..authors.map(author => {
      let orcid = author.at("orcid", default: none);

      box(inset: 0pt, {
        strong(author.name)
        if orcid != none {
          h(.2em)
          link("https://orcid.org/" + author.orcid, box(
            image(height: .6em, "images/orcid.svg"),
          ))
        }
      })

      if author.email != none {
        linebreak();
        link("mailto:" + author.email, 
          underline[#author.email]
        );
      }
      
      linebreak();
      raw(if orcid != none {
        author.orcid + " / " 
      } + str(author.number));
    }),
    box(
      height: 1em,
      width: 1%,
      none,
    ),
  )
}));

#set par(justify: true);
#set heading(numbering: "1.");

#columns(2)[
  
  = Introduction <introduction>
  
  #lorem(30);

  = Parsing <parsing>

  For the assignment we need to parse 2 different file types. Namely,
  - *The Aldebaran format*: used for state machines or LTSes;
  - and *mCRL2 $mu$-calculus format*: used for $mu$-calculus formulas.

  #let pest = link("https://pest.rs/", "pest");
  #let Pest = link("https://pest.rs/", "Pest");
  #let crates = link("http://crates.io/pest", "crates.io");
  To do that we need a parser. We used the #pest rust crate for its excellent
  ergonomics available from #crates. For both the $mu$-calculus and Aldebaran
  format the grammar was given. Since #pest uses PEGs or "Parsing Expression
  Grammars". They are similar to Context-Free Grammars that most of us know
  from automata. Namely, context free grammars do not have an order, meaning
  that the results can be ambiguous at times. PEGs are similar, but have an
  order. For example, take the rule `R`:

  #figure(
    block(inset: (bottom: .5em), breakable: true)[
      ```purs
      R = { "a" | "ab" }
      ```
    ],
    caption: [The given $mu$-calculus grammar.],
  ); <grammar_example>

  Even tho `"ab"` captures more of the input, it will never be used. As `"a"`
  captures anything before `"ab"`. #Pest uses these ordered rules to parse
  strings. Using the grammar you define. Take the $mu$-calculus grammar we
  where given in the assignment:

  #figure(
    block(inset: (bottom: .5em), breakable: true)[
      ```hs
      f,g ::= false | true | X | (f&&g) | (f||g) 
            | <a>f | [a]f | mu X.f | nu X.f
      ```
    ],
    caption: [The given $mu$-calculus grammar.],
  ); <mu_calc_grammar>

  This is completely translatable into #pest's format:

  #figure(
    block(inset: (bottom: .5em), breakable: true)[
      ```purs
      True = { "true" }
      False = { "false" }

      Fixed_Point = { Alpha_Upper_Case }
      Action = { Alpha ~ (Alpha | Number | "_")* }

      Or = { "(" ~ Expr ~ "||" ~ Expr ~ ")" }
      And = { "(" ~ Expr ~ "&&" ~ Expr ~ ")" }

      Box = { "[" ~ Action ~ "]" ~ Expr }
      Diamond = { "<" ~ Action ~ ">" ~ Expr }

      Nu = { "nu " ~ Fixed_Point ~ "." ~ Expr } 
      Mu = { "mu " ~ Fixed_Point ~ "." ~ Expr } 

      Expr = { False | ... | Mu }
      ```
    ],
    caption: [The #pest version of the $mu$-calculus grammar],
  ); <pest_example>

  After that, #pest transforms this at compile time into `Rule`s and
  implements the `Parser` function. So there isn't a run time cost.
  In case of malformed input it even has great errors:

  #figure(
    block(inset: (bottom: .5em), breakable: true)[
      ```hs
        [ERROR]: not valid formula --> 1:8
        |
      1 | [true]< >true
        |        ^---
        |
        = expected action
      ```
    ],
    caption: [An example error of our program],
  ); <formula_error>

  After you've parsed the string, it turns it into an AST or Abstract
  Syntax Tree. From here we just recurse on it, to turn it into an
  enum:
  
  #figure(
    block(inset: (bottom: .5em), breakable: true)[
      ```rs
      pub enum Formula {
        True,
        False,
        FixedPoint { identifier: str },
        And { left, Formula, right: Formula },
        Or { left, Formula, right: Formula },
        Diamond { action, str, right: Formula },
        ...
      }
      ```
    ],
    caption: [Simplified Rust code for the Formula enum.],
  ); <formula_enum>

  We do this using a recursive function that takes in our AST and returns a
  tree like structure. Every node in the the AST has a rule field, that is an
  enum you can match on:

  #figure(
    block(inset: (bottom: .5em), breakable: true)[
      ```rs
      fn to_formula(node: AST) {
        return match node.rule() {
          Rule::True => Formula::True,
          Rule::False => Formula::False,
          Rule::Or => Formula::Or {
            left: to_formula(node.left)
            right: to_formula(node.right)
          },
          ...
        }
      }
      ```
    ],
    caption: [Oversimplified Rust code to transform an AST.],
  ); <to_formula>

  = Naive <naive>

  The naive algorithm uses that same enum matching pattern as seen above:

  #figure(
    block(inset: (bottom: .5em), breakable: true)[
      ```rs
      fn _naive(
        state_machine: StateMachine,
        formula: Formula,
        lookup: Fn(str) -> Set<State>,
      ) -> Set<State> {
        return match formula {
          Formula::True => state_machine.all_states(),
          Rule::False => Set::empty(),
          Formula::Or { left, right } => {
            let left = _naive(state_machine, left);
            let right = _naive(state_machine, right);
            left.union(right)
          },
          ...
        }
      }

      fn naive(
        sm: StateMachine,
        f: Formula,
      ) -> bool {
        let result = _naive(sm, f, ...);
        return result.contains(sm.initial_state())
      }

      ```
    ],
    caption: [Oversimplified Rust code for the naive algorithm.],
  ); <naive_algo>

  All we do for the final result, is check if the initial state is in the set
  of states that satisfies the formula. If it does, the formula is satisfied,
  otherwise it is not.

  I did make some (hardware) optimizations that I made and think are really
  cool. If you don't want to read that because it is not part of the
  assignment, feel free to go to @Emerson_Lei.

  So, we store the set of states for the state machines as a set of numbers.
  The default implementation is a `HashSet`. Now, It needs a hash table with
  entries for all numbers in the set. Each number is a `u64` which is 64 bit,
  or 8 bytes. Therefore if we want to store 1.000.000 numbers if this set, we
  need at least $8 dot 1.000.000 = 80.000.000$ bytes. We can do much better.
  
  I found a wonderful data structure called a `FixedBitSet`. It stores a set
  of numbers using bits. So, each bit represents whether or not a given int is
  in the set by setting it. For example:

  ```
  0000000000000000000000000000000000000000000000...
  ```

  would be the empty set. If we wish to add a number, we set that specific
  number to a `1`. Let's say we add `0` we set bit 0 to `0`:

  ```
  ...0000000000000000000000000000000000000000000001
  ```

  To also add the number 2 we flip the 3rd bit to a `1`:

  ```
  ...0000000000000000000000000000000000000000000101
  ```

  This saves us 7.63 MiB for our 1 million number example per set. But it gets
  better. Lets say we wanted the intersection of 2 sets. Before we would have
  to go over the elements of the set and see if the element is in both. But
  since these numbers are represented as bits we can take the bit wise and `&`.
  As an example, `a & b` would become:

  ```
  a ...10010101011010101010110101010111000010010101
  b ...10101101110010110101010101010101010101010101
  & ...10000101010010100000010101010101000000000101
  ```

  The CPU can do this operation in a single cycle for 64 bits at a time. Which
  alone is already much faster then the multiple cycles it takes for the normal
  set to find out if 1 number is in both. However it gets even better...

  CPUs have special instructions that allow them to operate on multiple
  sections of data at the same time. These instructions are called `SIMD`
  instructions. Now, this means the CPU can do $4 dot 64 = #(4 * 64)$ bits of
  data at the same time. So 1 cycle checks #(4*64) numbers in the set. So it is
  REALLY fast. This change alone took the run time down from over 4 minutes to
  1 minute. Which I think is pretty cool.

  = Emerson-Lei <Emerson_Lei>

  #lorem(30);
];
