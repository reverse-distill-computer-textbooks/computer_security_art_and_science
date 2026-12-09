# Computer Security: Art and Science

Original study companion to Matt Bishop's *Computer Security: Art and Science*, second edition (Addison-Wesley Professional; released November 2018, ©2019; ISBN 9780321712332). It follows all 31 chapters and appendices A–H, with 740 numbered entries aligned to the [author-hosted publisher contents](https://nob.cs.ucdavis.edu/book/book-aands2/files/ComputerSecurity2e_TOC.pdf). See the [author's edition page](https://nob.cs.ucdavis.edu/book/book-aands2/index.html) for errata. Section numbers match the book; the explanations, wording, exercises, and diagrams are original.

Start with the [reading map](chapters/guide.md), browse the [Markdown files](chapters/), or serve the static reader from the repository root:

```sh
python3 -m http.server 8000 --bind 127.0.0.1
```

Open <http://127.0.0.1:8000/>. The reader needs JavaScript and loads pinned Markdown, sanitizer, and highlighting assets from jsDelivr and cdnjs. The Markdown files can be read offline. This repo does not assume a live GitHub Pages deployment.

## Run the Python and Rust labs

The [access decision lab](chapters/lab-access.md) checks an offline reference monitor against a full policy table. The [information flow lab](chapters/lab-flow.md) compares conservative static checking with exhaustive semantics for a finite Boolean language. Neither lab needs any packages beyond Python and a Rust compiler.

```sh
python3 examples/python/access.py
python3 examples/python/flow.py
rustc --edition=2021 --test examples/rust/access.rs -o /tmp/bishop-access-tests
/tmp/bishop-access-tests
rustc --edition=2021 --test examples/rust/flow.rs -o /tmp/bishop-flow-tests
/tmp/bishop-flow-tests
```

The guide focuses on security properties, policy enforcement, assurance, and defense. The toy examples use synthetic records and never contact a live system. Historical protocols and configurations are for context, not deployment recommendations. No textbook or publisher exercises are redistributed.
