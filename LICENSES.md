# Upstream notices

## Changelog tooling — MIT

The changelog scripts and tests in `scripts/` and the fragment conventions
are adapted from [rusty-bacnet on dev](https://github.com/jscott3201/rusty-bacnet/tree/dev)
under its [MIT licence](https://github.com/jscott3201/rusty-bacnet/blob/dev/LICENSE).
Copyright (c) 2026 Justin Scott <jscott3201@gmail.com>.
See [LICENSE-MIT](LICENSE-MIT) for the permission notice and disclaimer.

## Ontology sources

The [revision 1 pins](pins/upstream.json) identify the original files by
SHA-256. Their licences below apply independently of this project's MIT or
Apache-2.0 terms. Preserve these notices with redistributions.

## Brick 1.5.0 — BSD-3-Clause

`third_party/Brick.ttl` — [Brick v1.5.0 licence](https://github.com/BrickSchema/Brick/blob/v1.5.0/LICENSE).

```text
Copyright (c) 2016-2026, Brick Consortium, Inc.
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:

  1. Redistributions of source code must retain the above copyright
     notice, this list of conditions and the following disclaimer.

  2. Redistributions in binary form must reproduce the above
     copyright notice, this list of conditions and the following
     disclaimer in the documentation and/or other materials provided
     with the distribution.

  3. Neither the name of the copyright holder nor the names of any
     contributors may be used to endorse or promote products derived
     from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

## RealEstateCore 4.0 — BSD-3-Clause

Inlined in `third_party/Brick.ttl` — [REC v4.0.0 licence](https://github.com/RealEstateCore/rec/blob/v4.0.0/LICENSE).

The [Brick release](https://github.com/BrickSchema/Brick/releases/tag/v1.5.0)
includes REC terms. The REC pin covers the **same Brick.ttl bytes**, not a
separately downloaded REC release. `https://w3id.org/rec/recimports` is an
import identifier, not another gate input. [Brick's generator](https://github.com/BrickSchema/Brick/blob/v1.5.0/generate_brick.py#L1110-L1114)
removes the REC ontology header. Its [REC submodule](https://github.com/RealEstateCore/rec/blob/c3984ed78232165226a8764567adc4223eddcb2f/Source/SHACL/RealEstateCore/rec.ttl)
declares `4.0`; it is [47 commits after the tag](https://github.com/RealEstateCore/rec/compare/v4.0.0...c3984ed78232165226a8764567adc4223eddcb2f),
with the [same licence](https://github.com/RealEstateCore/rec/blob/c3984ed78232165226a8764567adc4223eddcb2f/LICENSE).

```text
BSD 3-Clause License

Copyright (c) 2022, RealEstateCore Consortium
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this
   list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.

3. Neither the name of the copyright holder nor the names of its
   contributors may be used to endorse or promote products derived from
   this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

## QUDT 3.3.0 — CC-BY-4.0

`third_party/unit.ttl` and `third_party/quantitykind.ttl` from
[QUDT.org](https://qudt.org/), [Units](https://qudt.org/3.3.0/vocab/unit.ttl)
and [Quantity Kinds](https://qudt.org/3.3.0/vocab/quantitykind.ttl), distributed
unchanged under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
The [v3.3.0 notice](https://github.com/qudt/qudt-public-repo/blob/v3.3.0/LICENSE.md)
requires attribution:

> Creative Commons Attribution 4.0 International License (CC BY 4.0),
> available at https://creativecommons.org/licenses/by/4.0/.
> Attribution should be made to QUDT.org

The unit graph also retains its complete UCUM `dcterms:rights` notice:

> This product includes all or a portion of the UCUM table, UCUM codes, and UCUM definitions
> or is derived from it, subject to a license from Regenstrief Institute, Inc. and The UCUM Organization.
> Your use of the UCUM table, UCUM codes, UCUM definitions also is subject to this license,
> a copy of which is available at http://unitsofmeasure.org.
> The current complete UCUM table, UCUM Specification are available for download at http://unitsofmeasure.org.
> The UCUM table and UCUM codes are copyright © 1995-2009, Regenstrief Institute, Inc. and the Unified Codes for Units of Measures (UCUM) Organization.
> All rights reserved.
> THE UCUM TABLE (IN ALL FORMATS), UCUM DEFINITIONS, AND SPECIFICATION ARE PROVIDED 'AS IS.' ANY EXPRESS OR IMPLIED WARRANTIES ARE DISCLAIMED,
> INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE.

## s223 — Apache-2.0, reference only

The [commit-pinned Open223 snapshot](https://raw.githubusercontent.com/open223/open223.info/9e264b1280d6c1683671ef69187b736fca69c13b/223p.ttl)
declares [Apache-2.0](https://www.apache.org/licenses/LICENSE-2.0) and:

> Copyright 2026 ASHRAE

The URL and digest record an observation, not a copy or a claim about the
licence of standard text. Never vendor s223 or load it in a gate. The mirror
commit identifies the served bytes; `version` records the source revision
in `owl:versionInfo`.

## Provenance and updates

The three closure files total 7,763,360 bytes, below 10 MiB. Vendor the
original Turtle files unchanged. Fetch QUDT directly from the `.ttl` URLs
in the manifest. These versioned endpoints are not immutable: the pinned
SHA-256 fails closed on any drift. Verify notices, source and version before
updating each file, byte count and digest together.

The [library baseline](https://github.com/jscott3201/open-control-library/blob/045ffaa9e5d255946a90b39f7b0b266947a9bed7/routines/ontology/ontology-pins.json)
pins Brick 1.4.4, QUDT 3.1.4 source files and the 223P PPR 2.1 compatibility
snapshot. The [ruled design](docs/design/brick-extension.md) instead needs
Brick 1.5.0 and its published QUDT 3.3.0 graphs. The newer s223 observation
does not replace the library's compatibility baseline. These are different
artifacts with intentionally different digests; the library advances separately.
