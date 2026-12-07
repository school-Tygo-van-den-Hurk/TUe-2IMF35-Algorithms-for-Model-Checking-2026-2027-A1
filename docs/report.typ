#set document(title: "Practical Assignment I");

#let authors = yaml("authors.yaml");
#set document(author: authors.map(author => author.name));

#set page(numbering: "1 / 1");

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
  
  = Introduction
  
  #lorem(30);

  = Parsing

  #lorem(30);

  = Naive

  #lorem(30);

  = Emerson-Lei

  #lorem(30);
];
