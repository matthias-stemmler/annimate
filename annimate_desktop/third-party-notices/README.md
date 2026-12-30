# Third-party notices

Where Annimate keeps the notices and licenses of the third-party code it contains:

- **In the app:** "Help" → "Third-party licenses" shows the contents of [`notices.json`](notices.json), see below
- **In some downloads and the user guide:** see [Outside the app](#outside-the-app)

## `notices.json`

This file is generated and must not be edited by hand. [`convert.jq`](convert.jq) builds it from three sources:

- Rust crates, as reported by [cargo-about](https://github.com/EmbarkStudios/cargo-about)
- npm packages, as reported by [Vite](https://vite.dev/config/build-options#build-license)
- [`manual.json`](manual.json) for what these two miss

### Format

- `annimateVersion`: version of Annimate the file was generated for
- `licenses`: the license texts, each stored once
  - `id`: license name plus the first package using the text, e.g. `MIT (rfd)`, followed by a number if that package has several such texts
  - `name`: name of the license, e.g. `MIT`
  - `text`
- `packages`
  - `name`, `version` and `url`, if known
  - `licenses`: `id`s of the license texts
  - `note`: Markdown shown in the app (optional). `convert.jq` adds it to crates
    - under the MPL-2.0, which asks for a link to the source code
    - whose license text still has placeholders

### Generating the file

- The [release workflow](../../.github/workflows/release.yml) generates it in every release PR, so on `main` it can be slightly outdated.
- A test fails if `annimateVersion` is not the current version.
- Generating it locally is only needed to try out a change, e.g. to `manual.json`.

To generate it locally, install cargo-about and jq and run this in `annimate_desktop`:

```sh
version=x.y.z # current version of Annimate

cargo licenses --output-file ../target/licenses.json
pnpm build:licenses
jq --slurp --arg version "$version" --slurpfile manual third-party-notices/manual.json --from-file third-party-notices/convert.jq ../target/licenses.json dist/.vite/license.json > third-party-notices/notices.json
```

- `cargo licenses` is an alias from [`.cargo/config.toml`](../.cargo/config.toml) that uses the template [`about.hbs`](about.hbs)
- `pnpm build:licenses` uses [`vite.config.licenses.ts`](../vite.config.licenses.ts)

## `about.toml`

[CI](../../.github/workflows/check-licenses-cargo.yml) rejects a Rust crate whose license is not listed in [`about.toml`](about.toml). If that happens:

- Avoid the crate, or
- accept its license for this crate only

There is no such check for npm packages.

## `manual.json`

This file is edited by hand:

- Take each license text from the license file in the package's repository.
- Make sure it contains the copyright notice.
- To turn the file into a JSON string, run `jq --raw-input --slurp . LICENSE`.
- When code is removed from the app, remove its entry as well.

### `additionalPackages`

Packages that the tools don't know about:

- Code that we build into the app or its installer gets one entry per package.
- Something that comes as a whole from someone else and is only in one of the downloads gets a single entry.

The current entries, in the order of the file. Each name links to where the text comes from:

| Entry | Contained in | Why the tools miss it |
| --- | --- | --- |
| [@tailwindcss/typography](https://github.com/tailwindlabs/tailwindcss-typography/blob/HEAD/LICENSE) | all downloads | only the CSS it generates is in the app |
| [libm](https://github.com/rust-lang/rust/blob/HEAD/library/compiler-builtins/libm/LICENSE.txt) | all downloads | part of the Rust standard library |
| [Microsoft WebView2 Loader](https://www.nuget.org/packages/Microsoft.Web.WebView2/1.0.3800.47/License) | Windows | comes with the crate webview2-com-sys, whose license doesn't mention it |
| [Nullsoft Scriptable Install System](https://github.com/kichik/nsis/blob/HEAD/COPYING) | Windows installer | added by the bundler |
| [react-hot-toast](https://github.com/timolins/react-hot-toast/blob/HEAD/LICENSE) | all downloads | code copied into the repo |
| [Rust standard library](https://github.com/rust-lang/rust/blob/HEAD/REUSE.toml) | all downloads | not a Cargo dependency |
| [shadcn/ui](https://github.com/shadcn-ui/ui/blob/HEAD/LICENSE.md) | all downloads | code copied into the repo |
| [Tailwind CSS](https://github.com/tailwindlabs/tailwindcss/blob/HEAD/LICENSE) | all downloads | only the CSS it generates is in the app |
| [tailwindcss-animate](https://github.com/jamiebuilds/tailwindcss-animate/blob/HEAD/LICENSE) | all downloads | only the CSS it generates is in the app |
| [Tauri GStreamer plugin](https://github.com/tauri-apps/tauri-gstreamer-plugin/blob/HEAD/LICENSE-MIT) | Debian package | a prebuilt file added by the bundler, see [Debian package](#debian-package) |
| [Tauri NSIS utilities](https://github.com/tauri-apps/nsis-tauri-utils/blob/HEAD/LICENSE_MIT) | Windows installer | a prebuilt file added by the bundler |
| [Vite](https://github.com/vitejs/vite/blob/HEAD/LICENSE) | all downloads | adds helper code of its own to the bundle |

### `licenseTextOverrides`

Texts for packages that come without a usable license file:

- **Rust crates:** cargo-about inserts a standard text with placeholders.
  - To find such crates, search `notices.json` for `<copyright holders>` and `<owner>`.
  - An override is only needed if code of the crate ends up in the app.
- **npm packages:** Vite has no text at all, and `convert.jq` fails until there is an override.

The current entries, in the order of the file. Each name links to where the text comes from:

| Entry | Why it has no usable license file |
| --- | --- |
| [alloc-stdlib](https://github.com/dropbox/rust-alloc-no-stdlib/blob/HEAD/LICENSE) | none in the crate |
| [block2, objc2 and related crates](https://github.com/madsmtm/objc2/blob/HEAD/LICENSE-MIT.txt) | none in the crates |
| [dlopen2, dlopen2_derive](https://github.com/OpenByteDev/dlopen2/blob/HEAD/LICENSE) | none in the crates |
| [mimalloc](https://github.com/microsoft/mimalloc/blob/HEAD/LICENSE) | none in the crate |
| [minisign-verify](https://github.com/jedisct1/rust-minisign-verify/blob/HEAD/LICENSE) | cargo-about doesn't recognize it |
| [webview2-com and related crates](https://github.com/wravery/webview2-rs/blob/HEAD/LICENSE) | none in the crates |

## Outside the app

### Debian package

- The package uses the libraries of the system, so it has no notices for them.
- [`copyright`](../src-tauri/bundle/linux/copyright) is installed as `/usr/share/doc/annimate/copyright`. It has Annimate's own license and points to the "Help" menu for the rest.
- The Tauri CLI adds a prebuilt GStreamer plugin to the package. Annimate doesn't use it, but Tauri can't leave it out. It has an entry in `manual.json`; the Rust crates compiled into it are not listed.
