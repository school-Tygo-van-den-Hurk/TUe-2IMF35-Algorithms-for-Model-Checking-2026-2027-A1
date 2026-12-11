#set document(title: "Assignment 1");

#let authors = yaml("authors.yaml");
#set document(author: authors.map(author => author.name));

#set page(width: 16*2em, height: 9*2em);
#set page(margin: 2em);

#let slide(body) = {
  pagebreak(weak: true);
  body
};

#slide(align(center + horizon, {
  title()
  grid(columns: authors.len(),
    ..authors.map(author => {
      set text(size: 7pt);
      author.name;
      let orcid = author.at("orcid", default: none);
      if orcid != none { h(2pt);
        let url = "https://orcid.org/" + orcid;
        box(link(url, image(height: .7em,
          "images/orcid.svg", 
        )))
      }
      let email = author.at("email", default: none);
      if email != none {
        linebreak();
        show link: it => underline(it);
        link("mailto:" + email, email)
      }
      let number = author.at("number", default: none);
      if number != none {
        linebreak();
        raw(str(number) + if orcid != none {
          " / " + str(orcid)
        } else { "" })
      }
    }),
  );
}));

#set page(numbering: "1");
#set page(number-align: right);

#slide([ = Part 1: Parsing
  - Grammar
    // pest crate
  - No internal rewriting
    // <a>true -> [!a]false
  - User feedback:
    // on mistakes:
    ```
    [ERROR]: not valid formula --> 1:5
      |
    1 | [a]< >true
      |     ^---
      |
      = expected action
    ```
]);

#slide([ = Part 1: Naive Algorithm
  - Slow Performance
    - Rust forcing Clones
      // Rust forced the clones of
      // large data structures
    - Use References
      // moving to references 
      // made things better
  - FixBitSet Data Structure
    - Faster / Smaller
      // basically vec<bit>
    - SiMD Instructions
      // operations are on bit level
  - 4x Performance Speedup
    - Started from 4 min
    - Down to 1 min
]);

#slide([ = Part 1: Emerson-Lei Algorithm
  - Data structures: `StateSet = Vec<bool>` + `Env` (`HashMap<&str, StateSet>`)
  - Key optimization: skip resetting inner fixpoint when polarity matches (`nu` in `nu`, `mu` in `mu`)
  - Must reset when polarity alternates (`mu` in `nu` → `false`; `nu` in `mu` → `true`)
    - Monotonicity: shrinking outer `nu` shrinks inner `mu`
  - **AD = 1, ND ≥ 2** → fewer iterations; **AD = 2** → same iterations as Naïve
]);

#slide([ = Part 1: Tests
  - Over 125 automated tests (`cargo test`)
    - Unit tests: `.aut` / `.mcf` parsing (`pest` grammar) and evaluator edge cases
    - Integration suites: `boolean`, `modal_operators`, `fix_points_only`, `combined` (24 formulas)
  - Cross-validation:
    - Naïve and Emerson–Lei agree on all satisfying state sets and verdicts
    - Reference outputs verified against **mCRL2**
]);

#slide([ = Part 1: Example LTS (`modal_operators` / `combined`)
  #set text(size: 8pt)
  #grid(
    columns: (1fr, 1.1fr),
    gutter: 1em,
    image("images/example_lts.svg", width: 100%),
    [
      - `[tau]false` → `{3, 5, 7}` (no outgoing `tau`)
      - `<tau>[tau]false` → `{1, 2, 4}` (`1→3`, `2→5`, `4→7` in one `tau`-step)
      - `<tau>[tau]true` → `{0, 1, 2, 4, 6}` (states with `tau`)
      - `<tau>false` → `∅` (cannot reach `false`)
      - `mu X. ([tau]X && (<tau>true || <a>true))` → `{3, 5}` (`7` lacks `tau`/`a`; `4→7` fails `[tau]X`)
    ],
  )
]);

#slide([ = Part 2a: Dining Philosophers ($N = 2..11$)
  - `invariantly_plato_starves` (`nu` in `nu`, `AD=1`): EL uses **~2.3× fewer iterations** (`140 → 59` at $N=11$)
  - Alternating formulas (`AD=2`): identical iteration counts
  - **Why `N` vs `Y`**:
    - `invariantly_*` fail (`N`) due to **deadlock** (all philosophers grab left fork)
    - `plato_infinitely_often_can_eat` holds (`Y`) via a cooperative cycle
]);

#slide([ = Part 2b: German Cache Coherence ($N = 2..5$)
  - **Why iterations match**: formulas are `ND=1`, `AD=2` (must reset), or hold everywhere (`fair_shared_access`)
  - **Why `N` vs `Y`**:
    - `inevitably_exclusive` fails (`N`): other clients can starve client 1 (`i`-loop)
    - Remaining 4 hold (`Y`): idle/cooperative schedules exist
]);

#slide([ = Part 2c: Board Game ($N = 50..500$)
  - `exists_winning_play` (`1/1/1`): `mu X.(<won>true || <choose1><choose2>X)`
  - `player2_wins` (`1/1/1`): `mu X.(<won>true || [choose1]<choose2>X)`
  - `player2_wins_infinitely_often` (`2/2/2`): `nu Y.mu X.((<won>true && [choose1]<choose2>Y) || [choose1]<choose2>X)`
    - `AD=2` → identical iterations for Naïve and EL
  - **Why `Y` vs `N`**: Player II can always force step $(3,3) \pmod{N+1}$
    - $3 \nmid (N+1)$ ($100,150,250,300,400,450$) → hits $(N,N)$ infinitely often (**`Y`**)
    - $3 \mid (N+1)$ ($50,200,350,500$) → Player I blocks $(N,N)$ (**`N`**)
]);

#slide([ = Naïve vs. Emerson–Lei: Speed & Complexity
  #set text(size: 8.5pt)
  - **ND vs. AD determines iteration count**:
    - `ND = 1` (e.g. `mu X.(<won>true || [choose1]<choose2>X)`): no nesting → identical iterations
    - `AD = 1, ND ≥ 2` (`nu X.(([i]X && [others]X) && nu Y.(<i>Y || <others>Y))`): EL skips resets → **2.3×–2.4× fewer iterations** (`140 → 59` at $N=11$; `6.83s → 3.69s` at $N=10$)
    - `AD = 2` (e.g. `nu Y.mu X.((<won>true && [choose1]<choose2>Y) || [choose1]<choose2>X)`): alternating `nu`/`mu` forces resets → identical iterations
  - **Per-iteration speed (bit vs. byte)**:
    - Naïve uses `FixedBitSet` (1 bit/state) while EL uses `Vec<bool>` (1 byte/state), increasing EL's duration on equal-iteration runs (`81.7s` vs `93.9s` on `dining_10`)
]);

#set page(numbering: none);

#slide(align(center + horizon, {
  heading(level: 1, "Demonstration");
}));

#slide(align(center + horizon, {
  heading(level: 1, "Questions?");
}));
