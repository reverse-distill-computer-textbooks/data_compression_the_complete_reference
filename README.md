# Data Compression: The Complete Reference

Independent study companion to David Salomon’s *Data Compression: The Complete Reference*, Springer first edition, original print ISBN 9780387982809. [Salomon’s own description](https://davidsalomon.name/DCadvertis/DcompAd.html) dates it 1997; the [Springer first-edition record](https://link.springer.com/book/10.1007/978-1-4757-2939-9) lists copyright 1998. These refer to the same first-edition structure, not the 2000 revision. The [publisher scan of the front matter](https://link.springer.com/content/pdf/bfm:978-1-4757-2939-9/1) provides the numbering: five chapters, nine appendices, and 91 numbered contents entries. Appendix G has no numbered section. Companion explanations, illustrations and code are original; the [license](LICENSE) does not apply to the source textbook.

Start at [the study map and lab](start.md) or use the [chapter index](CHAPTERS.md).

## Read locally

```sh
python3 -m http.server 8000
```

Open http://localhost:8000/. One manifest drives the chapter index and searchable reader, which uses version-pinned CDN scripts. The [GitHub Pages location](https://reverse-distill-computer-textbooks.github.io/data_compression_the_complete_reference/) applies if deployed; Pages is not enabled by this repository.

## Run the lab

```sh
python3 examples/python/bwt.py
python3 -m unittest discover -s tests -v
rustc --edition=2021 examples/rust/bwt.rs -o /tmp/salomon-bwt
/tmp/salomon-bwt
rustc --edition=2021 --test examples/rust/bwt.rs -o /tmp/salomon-bwt-test
/tmp/salomon-bwt-test
```

The small-block forward transform sorts rotations explicitly; the inverse uses occurrence ranks. This is neither bzip2 nor a complete compressor. The transform does not reduce length, and neither it nor move-to-front is an integrity check or a complete archive format.
