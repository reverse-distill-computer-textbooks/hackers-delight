# Hacker’s Delight: independent second-edition study guide

[Open the searchable reader](https://reverse-distill-computer-textbooks.github.io/hackers-delight/). The notes follow the 18 numbered chapters of Henry S. Warren Jr.'s *Hacker’s Delight*, second edition. The examples, exercises and explanations are original; this companion is not an official edition or a reproduction of the book. See the [publisher’s chapter and section list](https://www.pearson.com/en-us/subject-catalog/p/hackers-delight/P200000000672/9780321842688?tab=table-of-contents).

## Study and run the examples

Start with [word width](chapters/ch-01.md), then study [bit identities](chapters/ch-02.md) and [arithmetic bounds](chapters/ch-04.md). For validation work, try [constant division](chapters/ch-10.md), [CRC](chapters/ch-14.md), and [SECDED](chapters/ch-15.md). Compare each shortcut with a simpler reference, include boundary inputs, and check the target compiler or hardware before claiming a speedup.

The [Python and Rust labs](labs/README.md) use only their respective standard libraries. From the repo root:

```sh
python3 -m unittest discover -s tests -v
cargo test --locked --manifest-path labs/rust/Cargo.toml
python3 labs/check_parity.py
```

The original five topic modules and edition-history note are preserved under `notes/`, including their original reader bookmarks (`#chapter-01` through `#chapter-05` and `#edition-history`). Their C++ snippets are separate from the new tested lab suite.

Run `python3 -m http.server 8000` locally and visit [localhost:8000](http://localhost:8000/). The sidebar and chapter index share [one manifest](chapters.json). The reader uses pinned CDN libraries for rendered Markdown and syntax highlighting; it can fall back to plain text if they are unavailable. The original repository license applies to original companion materials, not the source textbook.
