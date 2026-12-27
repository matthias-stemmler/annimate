# Test corpora

- `empty_graphml.zip`
  - **Name:** `empty`
  - **Source:** generated using graphANNIS, consists only of a corpus node
- `nocoverage.demo_graphml.zip`
  - **Name:** `nocoverage.demo`
  - **Source:** generated using graphANNIS, consists of text "There is no coverage." and has no coverage components
- `nondefaultsegmentation.demo_graphml.zip`
  - **Name:** `nondefaultsegmentation.demo`
  - **Original source:** <https://corpus-tools.org/corpora/subtok.demo_relANNIS.zip>
  - **Adaptation:** Renamed corpus, renamed component Ordering/default_ns/norm to Ordering/grammar/norm
  - **License:** None stated at the source
- `parallel.sample_relANNIS.zip`
  - **Name:** `parallel.sample` (Sample parallel corpus)
  - **Source:** <https://corpus-tools.org/corpora/parallel.sample_relAnnis.zip>
  - **License:** None stated at the source
- `pcc2_v7_relANNIS.zip`
  - **Name:** `pcc2` (Potsdam Commentary Corpus 2)
  - **Source:** <https://corpus-tools.org/corpora/pcc2_v7_relANNIS.zip>
  - **License:** CC BY-NC-SA 4.0, see [Licensing](#licensing)
- `subtok.demo_relANNIS.zip`
  - **Name:** `subtok.demo` (Subtoken Demo)
  - **Source:** <https://corpus-tools.org/corpora/subtok.demo_relANNIS.zip>
  - **License:** None stated at the source
- `subtok.demo2_relANNIS.zip`
  - **Name:** `subtok.demo2` (Subtoken Demo 2)
  - **Original source:** <https://corpus-tools.org/corpora/subtok.demo_relANNIS.zip>
  - **Adaptation:** Renamed corpus, document and language
  - **License:** None stated at the source
- `subtok.demo3_relANNIS.zip`
  - **Name:** `subtok.demo3` (Subtoken Demo 3)
  - **Original source:** <https://corpus-tools.org/corpora/subtok.demo_relANNIS.zip>
  - **Adaptation:** Renamed corpus, document and language
  - **License:** None stated at the source
- `subtok.demo4_relANNIS.zip`
  - **Name:** `subtok.demo4` (Subtoken Demo 4)
  - **Original source:** <https://corpus-tools.org/corpora/subtok.demo_relANNIS.zip>
  - **Adaptation:** Renamed corpus, document and language, moved files to ZIP root (no top-level folder)
  - **License:** None stated at the source
- `subtok.demo_graphml.zip`
  - **Name:** `subtok.demo` (Subtoken Demo)
  - **Original source:** <https://corpus-tools.org/corpora/subtok.demo_relANNIS.zip>
  - **Adaptation:** Converted to GraphML
  - **License:** None stated at the source
- `subtok.demo_renamed_graphml.zip`
  - **Name:** `subtok.demo_renamed` (Subtoken Demo)
  - **Original source:** <https://corpus-tools.org/corpora/subtok.demo_relANNIS.zip>
  - **Adaptation:** Converted to GraphML, renamed .graphml file (but didn't change node names)
  - **License:** None stated at the source

## Licensing

The corpora from corpus-tools.org, including adapted versions, and the test snapshots derived from them are third-party material and _not_ covered by Annimate's Apache-2.0 license.

The `subtok.demo` corpus, on which several of the files are based, was created by Amir Zeldes.

### pcc2

`pcc2_v7_relANNIS.zip` is an unmodified copy of a sample of the [Potsdam Commentary Corpus](https://angcl.ling.uni-potsdam.de/resources/pcc.html) (PCC) by the University of Potsdam, created in project D1 of SFB 632. It consists of two annotated commentaries from the newspaper _Märkische Allgemeine Zeitung_, published in 2001:

- "Steilpass" by André Wirsing
- "Feigenblatt" by Melanie Katzenberger

The PCC is released under the [Creative Commons Attribution-NonCommercial-ShareAlike 4.0 International License](https://creativecommons.org/licenses/by-nc-sa/4.0/) (CC BY-NC-SA 4.0), and both texts are part of its [version 2.2](https://github.com/PeterBourgonje/pcc2.2). The sample itself does not come with a license statement. We treat it as being subject to the same terms, which do not permit commercial use.

The snapshots matching `../snapshots/*pcc2*.snap` contain excerpts from the sample and data derived from it, and are subject to the same terms.

References:

- Bourgonje, P., & Stede, M. (2020). [The Potsdam Commentary Corpus 2.2: Extending Annotations for Shallow Discourse Parsing](https://aclanthology.org/2020.lrec-1.133/). Proceedings of LREC 2020.
- Stede, M., & Neumann, A. (2014). [Potsdam Commentary Corpus 2.0: Annotation for Discourse Research](https://aclanthology.org/L14-1468/). Proceedings of LREC 2014.
