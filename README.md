# ![Annimate logo](annimate_desktop/src-tauri/icons/32x32.png) Annimate - Your Friendly ANNIS Match Exporter

This is a tool for the convenient export of query results (matches) from the [ANNIS](https://corpus-tools.org/annis/)[^1] system for linguistic corpora.

It is meant as a supplement to the ANNIS web interface and focuses on file export (as opposed to visualization) of the results of an ANNIS query.

> [!NOTE]
> Annimate is being developed by [Matthias Stemmler](https://github.com/matthias-stemmler) in cooperation with the [Lehrstuhl für Deutsche Sprachwissenschaft](https://www.uni-augsburg.de/de/fakultaet/philhist/professuren/germanistik/deutsche-sprachwissenschaft/) at the University of Augsburg.
>
> It is based on the [graphANNIS](https://corpus-tools.org/graphannis/) library by Thomas Krause.

Annimate can produce a CSV or an Excel file with one row per match, showing
- the matched nodes in their context in a KWIC (Key Word in Context) format,
- additional annotations of the matched nodes and the edges between them, and
- metadata on the corpus and document levels.

It is similar in functionality to a combination of the ANNIS `TextColumnExporter` and `CSVExporter`, but provides a friendlier user interface.

![Screenshot of Annimate](docs/readme/images/screenshot.png)

## User Guide

For a detailed explanation of how to work with Annimate, see the [User Guide](https://matthias-stemmler.github.io/annimate/user-guide/).

## Download

Annimate is available as a desktop application for Windows, Linux and macOS. The latest release can be downloaded through the links in the following table.

> [!IMPORTANT]
> Please read the [Installation](https://matthias-stemmler.github.io/annimate/user-guide/installation.html) section of the User Guide before installing, especially on macOS.

| Operating system | Format         | Installation required? | Auto-updates supported? | Download link                          |
| ---------------- | -------------- | ---------------------- | ----------------------- | -------------------------------------- |
| Windows          | Installer      | ➕                     | ✅                      | [Annimate_1.9.2_x64-setup.exe][1]      |
| Linux            | AppImage       | ➖                     | ✅                      | [Annimate_1.9.2_amd64.AppImage][2]     |
| Linux            | Debian package | ➕                     | ✅                      | [Annimate_1.9.2_amd64.deb][3]          |
| macOS (silicon)  | App Bundle     | ➕                     | ✅                      | [Annimate_1.9.2_aarch64.app.tar.gz][4] |
| macOS (Intel)    | App Bundle     | ➕                     | ✅                      | [Annimate_1.9.2_x64.app.tar.gz][5]     |

For a list of previous releases, see the [releases page](https://github.com/matthias-stemmler/annimate/releases).

## Feedback

If you have any kind of feedback on Annimate such as a bug report, documentation issue or idea for a new feature, please [create an issue](https://github.com/matthias-stemmler/annimate/issues/new/choose).

## Changelog

See [CHANGELOG.md](CHANGELOG.md)

## Publication

**Stemmler, M., & Zeman, S.** (2026). _Annimate: Ein Tool zum Datenexport aus den historischen Referenzkorpora._ Online-Only Publikationen Des Leibniz-Instituts für Deutsche Sprache, 16. <https://doi.org/10.21248/idsopen.16.2026.72>

## Further Materials

- Digitale Forschungsdaten in der germanistischen Sprachgeschichtsforschung, [Pre-Conference-Workshop zur GGSG-Jahrestagung 2026](https://www.uni-due.de/imperia/md/content/germanistik/gillmann/workshop_forschungsdatenmanagement_ggsg2026.pdf), 6. Oktober 2026, Universität Duisburg-Essen, Campus Essen: [Poster](docs/readme/documents/2026-ggsg-preconference-poster.pdf) (in German)
- 61\. Jahrestagung des Leibniz-Instituts für Deutsche Sprache "Deutsch im Wandel", [Methodenmesse](https://www.ids-mannheim.de/aktuell/veranstaltungen/tagungen/2025/methodenmesse/) am 12. März 2025, Congress Center Rosengarten Mannheim: [Poster](docs/readme/documents/2025-ids-methodenmesse-poster.pdf), [Abstract](https://www.ids-mannheim.de/fileadmin/aktuell/Jahrestagungen/2025/Methodenmesse/3_Annimate.pdf) (in German)

## License

Annimate is licensed under the Apache License, Version 2.0 (see [LICENSE](LICENSE) or https://www.apache.org/licenses/LICENSE-2.0). This does not apply to the posters linked above or to third-party material included in this repository, which are subject to their own terms. Annimate also contains third-party software, see the [third-party notices](annimate_desktop/third-party-notices/README.md).

[1]: https://github.com/matthias-stemmler/annimate/releases/download/v1.9.2/Annimate_1.9.2_x64-setup.exe
[2]: https://github.com/matthias-stemmler/annimate/releases/download/v1.9.2/Annimate_1.9.2_amd64.AppImage
[3]: https://github.com/matthias-stemmler/annimate/releases/download/v1.9.2/Annimate_1.9.2_amd64.deb
[4]: https://github.com/matthias-stemmler/annimate/releases/download/v1.9.2/Annimate_1.9.2_aarch64.app.tar.gz
[5]: https://github.com/matthias-stemmler/annimate/releases/download/v1.9.2/Annimate_1.9.2_x64.app.tar.gz

[^1]:
    **Krause, Thomas & Zeldes, Amir** (2016):
    _ANNIS3: A new architecture for generic corpus query and visualization._
    in: Digital Scholarship in the Humanities 2016 (31).
    <https://dsh.oxfordjournals.org/content/31/1/118>
