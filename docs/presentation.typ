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

#slide(outline());

#set page(numbering: "1");
#set page(number-align: right);

#slide([ = Parsing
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

#slide([ = Naive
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

#slide([ = Emerson-Lei
  
]);

#slide([ = Tests
  - Over 125 tests
    - Unit Tests
      // Parsing correctness.
      // evaluation correctness.
    - End-to-end
      // Parsing string ->
      // Evaluating ->
      // checking result
  - Output compared to mCRL2
    // ran mCRL2 on same input and 
    // compared results
  - Test from assignment links
    // Used tests from assignment as
    // end to end tests
]);

#set page(numbering: none);

#slide(align(center + horizon, {
  heading(level: 1, "Demonstration");
}));

#slide(align(center + horizon, {
  heading(level: 1, "Questions?");
}));
