# Combines the output of cargo-about and Vite with manual.json, see README.md for the formats
#
# - Input: one object per package and license text, with the keys used by Vite
#   - type: "crate" for Rust crates (only from cargo-about)
#   - name: name of the package
#   - version: version of the package
#   - url: repository of the package (only from cargo-about)
#   - identifier: identifier of the license, e.g. "MIT"
#   - text: text of the license (Vite leaves it out if the package has no license file)
# - Arguments:
#   - version: version of Annimate
#   - manual: content of manual.json
# - Output: license texts without duplicates, and packages referring to them, with a note if needed
#
# Example (version = "1.0.0", manual.json without entries):
#
# - Input:
#     { "name": "a", "version": "1.2.3", "identifier": "MIT", "text": "Text 1" }
#     { "name": "a", "version": "1.2.3", "identifier": "MIT", "text": "Text 2" }
#     { "name": "b", "version": "4.5.6", "identifier": "MIT", "text": "Text 1" }
# - Output:
#     {
#       "annimateVersion": "1.0.0",
#       "licenses": [
#         { "id": "MIT (a)", "name": "MIT", "text": "Text 1" },
#         { "id": "MIT (a) 2", "name": "MIT", "text": "Text 2" }
#       ],
#       "packages": [
#         { "name": "a", "version": "1.2.3", "licenses": ["MIT (a)", "MIT (a) 2"] },
#         { "name": "b", "version": "4.5.6", "licenses": ["MIT (a)"] }
#       ]
#     }

# Vite writes an array, cargo-about writes single objects
flatten + $manual[0].additionalPackages

# Replace license texts that are missing or contain placeholders
| ($manual[0].licenseTextOverrides | map(.text as $text | .packages[] | { key: ., value: $text }) | from_entries) as $textByName
| map(
    if .text == null or (.text | test("<(copyright holders|owner)>")) then
      .text = ($textByName[.name] // .text // error("No license text for \(.name), add it to licenseTextOverrides in manual.json"))
    else . end
  )

# Add notes to Rust crates that need them
| map(
    if .type == "crate" and .identifier == "MPL-2.0" then
      .note = "The source code is available at <https://crates.io/crates/\(.name)/\(.version)>"
    elif .type == "crate" and (.text | test("<(copyright holders|owner)>")) then
      .note = "This crate does not come with a usable license file, so the license text contains placeholders."
    else . end
  )

# Collect the packages that share a text
| group_by([.identifier, .text])
| map({ id: "\(.[0].identifier) (\(map(.name) | min))", name: .[0].identifier, text: .[0].text, packages: . })

# Number the texts that would otherwise have the same ID
| group_by(.id)
| map(to_entries[] | .value + if .key > 0 then { id: "\(.value.id) \(.key + 1)" } else {} end)

# Merge the entries of each package, leaving out the url and note if there is none
| {
    annimateVersion: $version,
    licenses: map({ id, name, text }),
    packages: (
      map(.id as $id | .packages[] + { id: $id })
      | group_by([(.name | ascii_downcase), .version])
      | map((.[0] | { name, version, url }) + { note: (map(.note // empty) | first), licenses: map(.id) } | map_values(values))
    )
  }
