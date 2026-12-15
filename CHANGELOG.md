# [1.16.0](https://github.com/konvert7/klint/compare/v1.15.1...v1.16.0) (2026-12-15)


### Bug Fixes

* **arch:** leave HTML comments out of a Markdown section's size ([cdfed89](https://github.com/konvert7/klint/commit/cdfed89c66a586307ac7eb1700345b066d8ceb82))
* **lint:** skip the rumdl gate on Windows ARM ([7c2524e](https://github.com/konvert7/klint/commit/7c2524e68e0ac71a027c8b2cf7779805d31f572d))


### Features

* **arch:** size windows for Markdown sections, and ignore code blocks in required text ([d91f98f](https://github.com/konvert7/klint/commit/d91f98f7b584b7931ff58b42fe365a8b4c494366))
* **cpp:** check #include against layer boundaries and deny-packages ([3ecde6d](https://github.com/konvert7/klint/commit/3ecde6dac6ab41c31d323643827b4236a97f2484)), closes [#include](https://github.com/konvert7/klint/issues/include)
* **cpp:** count C++ comments toward the comment budgets ([47a0fb7](https://github.com/konvert7/klint/commit/47a0fb73450d3d470bae7fabd61fc8c844019727))
* **cpp:** find polynomial loop nests in C++ ([0aa507d](https://github.com/konvert7/klint/commit/0aa507d156699bbf1ca17deeaa3fe004951f6cb6))
* **cpp:** measure C++ function length ([32fe0e1](https://github.com/konvert7/klint/commit/32fe0e180fcd8ccd15f23d761781b88e94f963e3))
* **cpp:** resolve #include through arch.includeDirs ([fd9328f](https://github.com/konvert7/klint/commit/fd9328ff2eaeac36b51d02302f9f6ffb3e8a02c7)), closes [#include](https://github.com/konvert7/klint/issues/include)
* **cpp:** resolve for-loop bound aliases and bare iterator-pair algorithms ([5533177](https://github.com/konvert7/klint/commit/553317766902ce8aff314a021a98779c5ea45803))
* **cpp:** run the blank-line rules on C++ ([07e5e9a](https://github.com/konvert7/klint/commit/07e5e9a8949b47d85ddb363a0fbf06e585a4c1a8))
* **cpp:** scan C++ sources and headers ([a74d2e3](https://github.com/konvert7/klint/commit/a74d2e30fbaf91d45e1b671bb98fbe41026e0318))
* **cpp:** score cognitive complexity in C++ ([f2956b8](https://github.com/konvert7/klint/commit/f2956b880e8f783a3e574e980214412e8aff957a)), closes [if/#ifdef](https://github.com/konvert7/klint/issues/ifdef)

## [1.15.1](https://github.com/konvert7/klint/compare/v1.15.0...v1.15.1) (2026-12-11)


### Bug Fixes

* **release:** retry npm publish on transient registry errors ([1d83c72](https://github.com/konvert7/klint/commit/1d83c729cd08cf9d11b9284d15450b71bb181868))

# [1.15.0](https://github.com/konvert7/klint/compare/v1.14.1...v1.15.0) (2026-12-11)


### Bug Fixes

* **rust:** resolve imports of crate-root items to the crate root ([066baab](https://github.com/konvert7/klint/commit/066baaba361477a8159a6aa427aa6d0e3a46f3e0)), closes [#60](https://github.com/konvert7/klint/issues/60)


### Features

* **arch:** check Markdown frontmatter and require text in any file ([91fb8e7](https://github.com/konvert7/klint/commit/91fb8e77dec8ad8f586d43f68339f21bb426f968))
* **arch:** pick list entries by a sibling value in key rules ([ca93bc4](https://github.com/konvert7/klint/commit/ca93bc4b6d0037d4f0f77790e448a475151bd89f))
* **arch:** require or forbid files and folders with arch.paths ([841b024](https://github.com/konvert7/klint/commit/841b024d638e3c5657ebac103b4dff6077e9f483))
* **config:** warn when a rule's scope contradicts the settings ([62cf086](https://github.com/konvert7/klint/commit/62cf086b33c959669be857f11680e8169d55af2d))

## [1.14.1](https://github.com/konvert7/klint/compare/v1.14.0...v1.14.1) (2026-12-05)


### Bug Fixes

* **rules:** don't tie a popped stack to the loop that fills it ([e8cd9e6](https://github.com/konvert7/klint/commit/e8cd9e64b8fc2c3e0c80ebcd3d456283c692bef7)), closes [#58](https://github.com/konvert7/klint/issues/58)

# [1.14.0](https://github.com/konvert7/klint/compare/v1.13.2...v1.14.0) (2026-12-04)


### Features

* **rules:** experimental polynomial-complexity rule ([a6c7c15](https://github.com/konvert7/klint/commit/a6c7c15fabf6488ed9a57d3bf07f908414cd4b5b))

## [1.13.2](https://github.com/konvert7/klint/compare/v1.13.1...v1.13.2) (2026-11-24)


### Bug Fixes

* **schema:** self-contained arch examples and v1 threshold replacements ([dac7839](https://github.com/konvert7/klint/commit/dac7839d779e9997e7a84a11d3eb70a70296bd58))

## [1.13.1](https://github.com/konvert7/klint/compare/v1.13.0...v1.13.1) (2026-11-22)


### Bug Fixes

* **config:** skip patchedDependencies in the exact-version check ([41029ca](https://github.com/konvert7/klint/commit/41029ca2958e5ab6ad62fa27c66bb5eac50a688c))

# [1.13.0](https://github.com/konvert7/klint/compare/v1.12.0...v1.13.0) (2026-11-22)


### Bug Fixes

* **arch:** match in: globs as globs, not as path prefixes ([bb84863](https://github.com/konvert7/klint/commit/bb84863e5c92f6d7f80e71ec9c102418fa9976b9))


### Features

* **arch:** check keys and values in JSON, YAML and TOML files ([7b8e15d](https://github.com/konvert7/klint/commit/7b8e15dbae76582f8e611e82f25d7f40b372b99b))
* **arch:** key lists with exclusions, glob segments and every-match required ([ed75b46](https://github.com/konvert7/klint/commit/ed75b4617b5655913400e3c0a489fafe7ea4d5cb))
* **arch:** run forbidden, singleton and maxLines on config and text files ([2b5ff84](https://github.com/konvert7/klint/commit/2b5ff8434452dcf5a53ba8280b1f2d52a8b17ad4))

# [1.12.0](https://github.com/konvert7/klint/compare/v1.11.0...v1.12.0) (2026-11-22)


### Bug Fixes

* **cli:** make --fix honour the selected reporter ([4f38914](https://github.com/konvert7/klint/commit/4f3891420ff27b1d34d1ef316803136ec94f2915))
* **files:** lint the project when --config is a relative "." ([8fcf712](https://github.com/konvert7/klint/commit/8fcf712751f15b4c74095aa9c077183d817698f0))
* **no-unguarded-json-parse:** report parses in catch and finally ([77a390a](https://github.com/konvert7/klint/commit/77a390a7a42fb6c16e28fb8457e54656b8e37eb3))


### Features

* **arch/imports:** report the column of the offending import path ([3365b2b](https://github.com/konvert7/klint/commit/3365b2bb240f6b3cce61c5017e096e95b815a86b))
* **blank-line-after-block:** add guards option for braceless exiting ifs ([42105e0](https://github.com/konvert7/klint/commit/42105e081079471787aa95ead17f9153a5f566af))
* **blank-line-before-control-flow:** add guards option to keep guard runs together ([cbcda51](https://github.com/konvert7/klint/commit/cbcda515ca6a6160af56ceae9b15d81cd2fdcb63))
* **cli:** add --fix=safe and file paths to limit what --fix changes ([ada90c4](https://github.com/konvert7/klint/commit/ada90c48a46e1fbed84bf9317d678e0424589f71))
* **files:** skip files git ignores, on by default ([0a2d4b2](https://github.com/konvert7/klint/commit/0a2d4b29fc75ac82feda6d32f90cffb021384e95))
* **naming-convention:** check function and class names per language ([58eb9f1](https://github.com/konvert7/klint/commit/58eb9f193b56c9a393670cc7ee32a4e821944cf0))
* **output:** report columns for nine more rules and arch patterns ([46ce397](https://github.com/konvert7/klint/commit/46ce397dec56b6917784a44fd01987eaff1d5fc9))

# [1.11.0](https://github.com/konvert7/klint/compare/v1.10.0...v1.11.0) (2026-11-21)


### Features

* **output:** add column and endColumn to JSON violations that know them ([b405d42](https://github.com/konvert7/klint/commit/b405d42c4d3cb5af917fa10518f67d312665735c))

# [1.10.0](https://github.com/konvert7/klint/compare/v1.9.0...v1.10.0) (2026-11-21)


### Features

* **vscode:** add a VS Code extension that shows klint diagnostics inline ([99c89a3](https://github.com/konvert7/klint/commit/99c89a338a89f7e4d9c43c1d053703900cff8478))
* **vscode:** use the klint.dev apple icon as the extension icon ([37f974e](https://github.com/konvert7/klint/commit/37f974e3f495939f5dc9493827d5f8e621fda460))

# [1.9.0](https://github.com/konvert7/klint/compare/v1.8.0...v1.9.0) (2026-11-21)


### Features

* **output:** add --reporter with text, json and github formats ([1c0d3dd](https://github.com/konvert7/klint/commit/1c0d3ddd52fcfab1a052159feae33d09f77edc86))

# [1.8.0](https://github.com/konvert7/klint/compare/v1.7.1...v1.8.0) (2026-11-14)


### Bug Fixes

* **hooks:** clear git's repository env vars before tests run ([92d64da](https://github.com/konvert7/klint/commit/92d64dad248c09bfd6d597ac0b7be86bcc8f09fe))


### Features

* **output:** colour text output and underline the offending span ([6c61a8b](https://github.com/konvert7/klint/commit/6c61a8b4e8e811c57886a5c8b2d94db91ee46e9c))

## [1.7.1](https://github.com/konvert7/klint/compare/v1.7.0...v1.7.1) (2026-11-14)


### Bug Fixes

* **migrate:** move experimental rules to rules.experimental ([096d741](https://github.com/konvert7/klint/commit/096d7418322e9ab038ec5490f71895b544ae34c0))

# [1.7.0](https://github.com/konvert7/klint/compare/v1.6.0...v1.7.0) (2026-11-13)


### Features

* **output:** tell the reader to run klint --fix when a violation is fixable ([2b2f574](https://github.com/konvert7/klint/commit/2b2f574b1bdf40985d54a985cd22b882678f09a7))

# [1.6.0](https://github.com/konvert7/klint/compare/v1.5.3...v1.6.0) (2026-11-12)


### Features

* **config:** add rules.experimental group with no-date-equality and no-floating-promise ([fe3048c](https://github.com/konvert7/klint/commit/fe3048c24fe6ab063e55b503e5b2ef7e64d5b22e))

## [1.5.3](https://github.com/konvert7/klint/compare/v1.5.2...v1.5.3) (2026-11-12)


### Bug Fixes

* **no-string-match:** autofix to /re/.exec(s) instead of new RegExp(/re/).exec(s) ([aca69ca](https://github.com/konvert7/klint/commit/aca69cad459c4e2173c8ee0a050d2d8f427b0b41))

## [1.5.2](https://github.com/konvert7/klint/compare/v1.5.1...v1.5.2) (2026-11-12)


### Bug Fixes

* **migrate:** name the config with its directory in migrate and --fix output ([0a78e93](https://github.com/konvert7/klint/commit/0a78e9388647a49d8274c9b42ce45ea02aa51472))

## [1.5.1](https://github.com/konvert7/klint/compare/v1.5.0...v1.5.1) (2026-11-12)


### Bug Fixes

* **config:** mixed keys in list entries, clearer migrate --check message ([3704450](https://github.com/konvert7/klint/commit/37044506569725c72a26b82f5879859b22a3a1e2))

# [1.5.0](https://github.com/konvert7/klint/compare/v1.4.1...v1.5.0) (2026-11-12)


### Features

* **klint:** migrate max/severity to warn/error in one klint migrate run ([4b0de8f](https://github.com/konvert7/klint/commit/4b0de8fff2c80b7fa19ce124b34963ef88869318))
* **klint:** warn/error limits and per-glob lists for threshold rules ([5dc6c67](https://github.com/konvert7/klint/commit/5dc6c676e23436892db1432cd84568654d0e909d))

## [1.4.1](https://github.com/konvert7/klint/compare/v1.4.0...v1.4.1) (2026-11-12)


### Bug Fixes

* **complexity:** score cognitive complexity like SonarJS ([3c2293d](https://github.com/konvert7/klint/commit/3c2293d1a05a3d5899053ac9fde6ae29ae05d5ab))
* **tests:** keep sonarjs scratch dir on disk under target, not /tmp ([fd56cf9](https://github.com/konvert7/klint/commit/fd56cf91290d7148462e486825797784e993a847))
* **tests:** resolve sonarjs scratch dir to its real path for eslint on macOS ([a48721b](https://github.com/konvert7/klint/commit/a48721b34e6ef82d876c44ba3a5693b668320db3))

# [1.4.0](https://github.com/konvert7/klint/compare/v1.3.1...v1.4.0) (2026-11-12)


### Bug Fixes

* **config:** find klint.yml and parse it as JSON ([2457ad4](https://github.com/konvert7/klint/commit/2457ad45e796ffa57eb112e462c56beea0c30f81))
* **migrate:** debug-only forced mismatch hook for the findings proof ([70cae91](https://github.com/konvert7/klint/commit/70cae91f64f86863a9dea996e26ae34d9b50faba))
* **migrate:** drop inline test module from proof.rs ([03dbd0e](https://github.com/konvert7/klint/commit/03dbd0e8422b3cd8e1cc6c259e7b1fa583f0fabf))
* **migrate:** prove findings against a real temp config, drop env mismatch hook ([b643572](https://github.com/konvert7/klint/commit/b6435728f0e6204c7fa92d54c1daa1309becda01))
* **migrate:** warn on migrate errors during --fix and unit-test first_difference ([096e32d](https://github.com/konvert7/klint/commit/096e32d39c6d3351576d3efdafa5113c1518c3a9))
* stop find_config from reading klint.yml ([b834c5a](https://github.com/konvert7/klint/commit/b834c5ae72611cf002bd2fd07ccc298d0e1466bd))


### Features

* **config:** add v2 rule groups, klint migrate and the config-keys manifest ([aa2f696](https://github.com/konvert7/klint/commit/aa2f696b60871862d9850da0e99746c136a45c4a))

## [1.3.1](https://github.com/konvert7/klint/compare/v1.3.0...v1.3.1) (2026-11-12)


### Bug Fixes

* **arch:** strip .mjs and .cjs from single-file layer prefixes ([78fe7ae](https://github.com/konvert7/klint/commit/78fe7ae20cd85bb8c0d3792757160869df1da4f1))
* **files:** lint .mjs and .cjs sources like other JavaScript ([5132604](https://github.com/konvert7/klint/commit/51326046ec32a78065789a07a2c6e9c657b36a7f))

# [1.3.0](https://github.com/konvert7/klint/compare/v1.2.0...v1.3.0) (2026-11-12)


### Bug Fixes

* **klint-rs:** skip line breaks inside comments in function-length ([919bec7](https://github.com/konvert7/klint/commit/919bec712c9a915757f61a41e1757b36ec7343b1))


### Features

* **klint-rs:** add the function-length rule ([4f99761](https://github.com/konvert7/klint/commit/4f997611c225d64e07f16514073ff30dc9ec7e69))


### Performance Improvements

* **klint-rs:** cut per-node overhead in the function-length walk ([5c7d1ee](https://github.com/konvert7/klint/commit/5c7d1ee731cbe979e1fe9fe3e8eca0b1febb6966))

# [1.2.0](https://github.com/konvert7/klint/compare/v1.1.0...v1.2.0) (2026-11-12)


### Bug Fixes

* **klint-rs:** nest only the let-else block and score Swift boolean chains by precedence ([ca07b0f](https://github.com/konvert7/klint/commit/ca07b0ffc4b21a37ba5c1030dc5ff70dcccb3906))
* **klint:** score finally and logical operators like Biome ([bba863d](https://github.com/konvert7/klint/commit/bba863d647aacf475c16e695ef5e3e81ff12a6c1))


### Features

* **klint:** add cognitive-complexity rule ([fa8479b](https://github.com/konvert7/klint/commit/fa8479b599b19891cb652b6f6ed638e05e61d7d8))


### Performance Improvements

* **klint-rs:** score cognitive complexity during the shared index walk ([800201b](https://github.com/konvert7/klint/commit/800201b05de5d8978fde7eed3229df29dca27967))

# [1.1.0](https://github.com/konvert7/klint/compare/v1.0.2...v1.1.0) (2026-11-11)


### Bug Fixes

* **rust:** skip docstrings and directive lines in blank-line rules ([9b1fff5](https://github.com/konvert7/klint/commit/9b1fff5a10037d906f9dc79c0d0f98b61264454b)), closes [else/#endif](https://github.com/konvert7/klint/issues/endif)


### Features

* add .dark-factory.json config ([963a944](https://github.com/konvert7/klint/commit/963a944e4641fa2975e8c7baa6ad26fd004de7e7))
* **rust:** add blank-line rules around control flow ([57e85bf](https://github.com/konvert7/klint/commit/57e85bf6775907e9702bb3ad8cc8f771ce3d7deb))

## [1.0.2](https://github.com/konvert7/klint/compare/v1.0.1...v1.0.2) (2026-11-10)


### Bug Fixes

* **python:** build the musllinux wheel from the local python directory ([7cac05b](https://github.com/konvert7/klint/commit/7cac05ba93c2eeccb973e225dd5aa9d02be9ed1d))

## [1.0.1](https://github.com/konvert7/klint/compare/v1.0.0...v1.0.1) (2026-11-10)


### Bug Fixes

* **npm:** build the Linux glibc binaries against glibc 2.28 ([871bb78](https://github.com/konvert7/klint/commit/871bb7802edcb12119ea43848f9347ee7f0a8ea8))
* **windows:** link the C runtime statically into the MSVC binary ([0f0b979](https://github.com/konvert7/klint/commit/0f0b979974966bfa97a466a43c1af551b9e89ff2))

# [1.0.0](https://github.com/konvert7/klint/compare/v0.38.0...v1.0.0) (2026-11-10)


* feat!: run the native binary from the npm package and remove the TS engine ([a518c30](https://github.com/konvert7/klint/commit/a518c30976918d813650fd7163d92901069aa3de))


### Bug Fixes

* **npm:** ask Yarn to unplug the native platform packages ([f65fbd7](https://github.com/konvert7/klint/commit/f65fbd731beb5c27271b2490c6c731070735d22d))


### Features

* add support for additional native Linux binaries ([772095d](https://github.com/konvert7/klint/commit/772095d765d39ab821227599779093931f29944b))
* **homebrew:** install the linux-x64 and linux-arm64 archives on Linux ([a8b0dab](https://github.com/konvert7/klint/commit/a8b0dab32b8dd0972d313154571643511e6699a1))
* **npm:** run the win32-x64 binary on Windows on Arm ([3681698](https://github.com/konvert7/klint/commit/36816982248c2a800a6abf054d21714187790f22))
* **rust:** call the CLI klint in usage, help and --version ([28af6d1](https://github.com/konvert7/klint/commit/28af6d14dedbc494be4e2482b90a1ccf2788a993))


### BREAKING CHANGES

* the npm package runs the Rust engine only. --engine,
--rules and --debug are removed. Custom rules in klint.rules.ts and the
type-checker rules no-floating-promise, no-misused-promises,
no-date-equality, no-optional-chain-on-non-nullable and
no-object-in-template are ignored with a klint/unsupported-rule warning.

Co-authored by Jarvis · https://github.com/kovrichard/portable-agent-layer

# [0.38.0](https://github.com/konvert7/klint/compare/v0.37.1...v0.38.0) (2026-11-10)


### Bug Fixes

* **rust:** read config files that start with a byte-order mark ([8b1096d](https://github.com/konvert7/klint/commit/8b1096db3b1a461ada8af8c7cbadccca8e0ed1ee))
* **rust:** start error messages with klint: instead of klint-rs: ([6673661](https://github.com/konvert7/klint/commit/66736615d9e724d3bab153fb3baf8f2bffbab23e))


### Features

* **rust:** warn about unknown config keys and invalid severities ([b4835d5](https://github.com/konvert7/klint/commit/b4835d529377c180fd9358ffddfa9544c94d5375))

## [0.37.1](https://github.com/konvert7/klint/compare/v0.37.0...v0.37.1) (2026-11-09)


### Bug Fixes

* **rust:** exclude only matching files for negated wildcard arch scopes ([e494eed](https://github.com/konvert7/klint/commit/e494eeda0dd929cab8b45f9dcb25293dac5065eb))
* **rust:** read a leading ./ in scope patterns as the root ([3d6508e](https://github.com/konvert7/klint/commit/3d6508e02cf18fefee086b855d6375e12ae7adc7))

# [0.37.0](https://github.com/konvert7/klint/compare/v0.36.0...v0.37.0) (2026-11-09)


### Bug Fixes

* **rust:** emit fixes for violations that span several lines ([d9c9704](https://github.com/konvert7/klint/commit/d9c9704998746192303695397555ea4b7aa018a9))
* **rust:** give each test fixture its own folder in target/tmp ([7b643b5](https://github.com/konvert7/klint/commit/7b643b54819b71bfa688a9ee53d2530302629945))
* **rust:** make --fix all-or-nothing ([c4e67d4](https://github.com/konvert7/klint/commit/c4e67d4fe7ac6d54a3b7320a7370a57d60eb6b99))
* **rust:** read tsconfig.json the way TypeScript does ([420a649](https://github.com/konvert7/klint/commit/420a6492e2ad3d70d5a190960b73be31981deaa3))
* **rust:** stop --fix from looping forever ([37a4372](https://github.com/konvert7/klint/commit/37a43728b27dcc1c7a1205d35f18c461ecea8ac1))


### Features

* **rust:** apply autofixes with --fix in the Rust engine ([2686716](https://github.com/konvert7/klint/commit/26867160019b9bdf8d5033c55625efb1489b6b82))
* **rust:** expand plugins in the Rust engine ([1f52060](https://github.com/konvert7/klint/commit/1f520602f657fc89341f4cc76c85bab5dc6cd61c))
* **rust:** generate klint.schema.json from the Rust config types ([91eef0e](https://github.com/konvert7/klint/commit/91eef0ef0935f87fe192ab8c70175067aa2ef62a))
* **rust:** port no-async-predicate to the Rust engine ([3179fc8](https://github.com/konvert7/klint/commit/3179fc86b6493f74d30c1b27a32c3109e231f82d))
* **rust:** print violations in text mode like the TS engine ([660071a](https://github.com/konvert7/klint/commit/660071ad370851cdccfbb13c63fdb997ddfdb6ca))
* **rust:** warn about rules the Rust engine cannot run ([8d9d5c9](https://github.com/konvert7/klint/commit/8d9d5c9d3fd7b041d21371f6914d80417dc51ad2))

# [0.36.0](https://github.com/konvert7/klint/compare/v0.35.2...v0.36.0) (2026-10-13)


### Features

* **stats:** enhance statistics tracking to include violations reported ([a35bf7b](https://github.com/konvert7/klint/commit/a35bf7bcc09b8d00db32c0c4c765c81a4eb10d36))

## [0.35.2](https://github.com/konvert7/klint/compare/v0.35.1...v0.35.2) (2026-10-13)


### Bug Fixes

* add missing flags to skill ([e033a13](https://github.com/konvert7/klint/commit/e033a130979585048ffc878c45b1a4afabde74e5))

## [0.35.1](https://github.com/konvert7/klint/compare/v0.35.0...v0.35.1) (2026-10-12)


### Bug Fixes

* build packages once ([b3013e7](https://github.com/konvert7/klint/commit/b3013e7646313a67dd045235ba48ce0ee61da1ac))

# [0.35.0](https://github.com/konvert7/klint/compare/v0.34.0...v0.35.0) (2026-10-12)


### Features

* auto-increase version in crate meta ([6d900de](https://github.com/konvert7/klint/commit/6d900def19dad89accd5ea7cc972db0432a39506))
* **stats:** add statistics tracking for lint runs ([24f9879](https://github.com/konvert7/klint/commit/24f987929a5ad40c299624753ab4d24fcaa63408))

# [0.34.0](https://github.com/konvert7/klint/compare/v0.33.1...v0.34.0) (2026-08-13)


### Features

* **prompt:** implement interactive skill installation prompts ([116a6ff](https://github.com/konvert7/klint/commit/116a6ff79d093b0976d1cc5f27efb4e0ba3ac076))
* **skill:** add GitHub Copilot support in agent skill directories and update documentation ([9871b71](https://github.com/konvert7/klint/commit/9871b713b45810d62eceac3105b742ba1c5925f9))

## [0.33.1](https://github.com/konvert7/klint/compare/v0.33.0...v0.33.1) (2026-08-13)


### Bug Fixes

* **cli:** enhance argument handling and add skill installation validation ([815bec8](https://github.com/konvert7/klint/commit/815bec816523cc66e9d71265a9010340c1479b9d))
* **install:** improve symlink handling and fallback installation for skills ([3e5611d](https://github.com/konvert7/klint/commit/3e5611dfc801ccf4c2a8c8afc5a34748b189a868))
* **install:** streamline link removal and enhance test assertions for skill installation ([6453331](https://github.com/konvert7/klint/commit/6453331c09bc6e63a599ae5943dfbcd909c58eee))
* **install:** update skill installation process ([69efa73](https://github.com/konvert7/klint/commit/69efa73734a5d9bfa146ab91cbd0dcde2e342cce))
* **skill:** implement skill installation for other languages ([4399d12](https://github.com/konvert7/klint/commit/4399d123c033ec2396ee08b6d84ddc9181f205e4))

# [0.33.0](https://github.com/konvert7/klint/compare/v0.32.0...v0.33.0) (2026-07-31)


### Features

* **nuget:** distribute klint as a .NET tool via NuGet ([9b648bf](https://github.com/konvert7/klint/commit/9b648bf663f5efbe6856e7d6b0ae4b73154f440e))

# [0.32.0](https://github.com/konvert7/klint/compare/v0.31.0...v0.32.0) (2026-07-31)


### Features

* **csharp:** recognize and parse C# sources in the Rust engine ([01be683](https://github.com/konvert7/klint/commit/01be6832141eba4af897b81099ee1110bb5add12))
* **csharp:** resolve C# using imports across layer boundaries ([f4a0f83](https://github.com/konvert7/klint/commit/f4a0f835d09397655631da6d21506ace982afa17))
* **csharp:** scan C# using directives and enforce deny-packages ([8bbfd97](https://github.com/konvert7/klint/commit/8bbfd97070437088ae7de8bc6e1e80b30cc1feab))

# [0.31.0](https://github.com/konvert7/klint/compare/v0.30.0...v0.31.0) (2026-07-30)


### Bug Fixes

* **comments:** scan past template literal substitutions ([11f8255](https://github.com/konvert7/klint/commit/11f8255df6949c2c97243833572c70f0d1076e87))


### Features

* **schema:** ship the config schema in the published package ([64f86ee](https://github.com/konvert7/klint/commit/64f86ee4209fadd7f2717653671a84e2224131c7))

# [0.30.0](https://github.com/konvert7/klint/compare/v0.29.0...v0.30.0) (2026-07-30)


### Bug Fixes

* **docs:** handle python docstrings correctly ([f0f7113](https://github.com/konvert7/klint/commit/f0f711338b3a1b301a68777f27a0ed2c5749bfa2))
* **rust:** enhance file exclusion logic to support individual files and update documentation ([5d143d8](https://github.com/konvert7/klint/commit/5d143d843d6591e965bfa76702946e7ac2454d01))


### Features

* **version:** allow linting and showing a warning when the schema and installed versions mismatch ([fb0ef04](https://github.com/konvert7/klint/commit/fb0ef046e0290056c779ce585db1aaa3b1e586b1))

# [0.29.0](https://github.com/konvert7/klint/compare/v0.28.0...v0.29.0) (2026-07-30)


### Features

* **comments:** add option to ignore patterns from comment density ([7e862d2](https://github.com/konvert7/klint/commit/7e862d2f165df66a622e8caf0e796ea2e46fd937))

# [0.28.0](https://github.com/konvert7/klint/compare/v0.27.0...v0.28.0) (2026-07-30)


### Bug Fixes

* enhance Python import handling to support multi-target imports and relative imports ([0343541](https://github.com/konvert7/klint/commit/03435410ed024f4f8be5ecf04eb7d48994474e34))
* **python:** resolve namespace packages without __init__.py ([87ccfdc](https://github.com/konvert7/klint/commit/87ccfdc521016b5a562e4b2f1e33a544b3cbf679))


### Features

* add deny-packages rule to block specific npm packages and node: builtins ([d3fbca7](https://github.com/konvert7/klint/commit/d3fbca7d4cd74bbf7ad3e89bd8f70d37b25a38e1))
* **arch:** enhance deny-packages to support Python modules and stdlib ([bcd0346](https://github.com/konvert7/klint/commit/bcd0346697f339467f3caccb503af8e0bc2b9dc4))
* **arch:** extend deny-packages to Swift modules ([bb5270a](https://github.com/konvert7/klint/commit/bb5270a5cf8dfe8e51bb56af72056bf56de73590))
* **arch:** treat re-export specifiers as imports in both engines ([30e6055](https://github.com/konvert7/klint/commit/30e60552b1286c53e92fc03d9fb7827faf8673bb))
* **python:** enhance import handling for type-only references ([71a24a6](https://github.com/konvert7/klint/commit/71a24a623fe8f97f7e1ede8282b2b3ee96858cb6))
* **rust:** scan Rust sources with tree-sitter ([b1ae100](https://github.com/konvert7/klint/commit/b1ae10010c13490250204b5a82f814f5c0b977c6))
* **swift:** parse Swift with tree-sitter instead of a line scan ([b476526](https://github.com/konvert7/klint/commit/b476526d0fc913517beb5be10dac2208e1e1cfae))


### Performance Improvements

* **engine:** enhance file reading and processing with parallelism ([da49e60](https://github.com/konvert7/klint/commit/da49e60351734d175951e6bdc2a5a2451b5f9dc6))

# [0.27.0](https://github.com/konvert7/klint/compare/v0.26.0...v0.27.0) (2026-07-25)


### Bug Fixes

* order violations the same way ([2a8e0f5](https://github.com/konvert7/klint/commit/2a8e0f53a5ef8a0b1a84c0ce1e603547b10aca4a))


### Features

* add comment budget rules for density and block limits ([17593a1](https://github.com/konvert7/klint/commit/17593a16597684634a0b82bf86b11fa6fcdcdd29))
* configure comment limits ([7299617](https://github.com/konvert7/klint/commit/7299617612004c4bab5af6b773cbbe4c3555878e))

# [0.26.0](https://github.com/konvert7/klint/compare/v0.25.0...v0.26.0) (2026-07-03)


### Features

* enhance syntax tree parsing with TreeCache for improved performance ([a0262e0](https://github.com/konvert7/klint/commit/a0262e047940f9cb9e7669ce529b6e389748991c))
* run arch and supported rules concurrently ([89b59d4](https://github.com/konvert7/klint/commit/89b59d4a5953bc9a39d2753a6c924be1063eed89))

# [0.25.0](https://github.com/konvert7/klint/compare/v0.24.1...v0.25.0) (2026-06-17)


### Bug Fixes

* **rust:** handle ** the same way as ts does ([76b242e](https://github.com/konvert7/klint/commit/76b242e0a9b2d7e35cd4365599061c4ee5f55773))


### Features

* add regex support for pattern matching in linting rules ([ca72209](https://github.com/konvert7/klint/commit/ca722092052f73f42f86757ff34aacaa892b4ed5))
* **cli:** restructure CLI to satisfy line count limit ([715cb3a](https://github.com/konvert7/klint/commit/715cb3ad81ee0320c5a3835f1071cb5a95f77b48))
* implement maxLines rule for file line count enforcement ([b2331fb](https://github.com/konvert7/klint/commit/b2331fb8691941bea4a0c0c9b708b89e7b53fbaf))

## [0.24.1](https://github.com/konvert7/klint/compare/v0.24.0...v0.24.1) (2026-06-07)


### Bug Fixes

* **skill:** extend with jsx-element docs ([54e0faa](https://github.com/konvert7/klint/commit/54e0faa12ab2887d3de4601073189796286ac4e0))

# [0.24.0](https://github.com/konvert7/klint/compare/v0.23.0...v0.24.0) (2026-05-27)


### Features

* add homebrew deployment ([c7aeee3](https://github.com/konvert7/klint/commit/c7aeee38c4480e3e606d9f3fc12da0a1afe62141))

# [0.23.0](https://github.com/konvert7/klint/compare/v0.22.0...v0.23.0) (2026-05-27)


### Features

* **package:** add --version flag and swift artifact creation in CI ([64b31d4](https://github.com/konvert7/klint/commit/64b31d49436b57fd27339d5c4993fb22acdd300d))
* **swift:** add support for Swift files in architecture rules ([6573193](https://github.com/konvert7/klint/commit/657319380260aa4fb6a151376d12dc6625af23c1))
* **swift:** enhance architecture rules to support Swift imports and module resolution ([fe058a7](https://github.com/konvert7/klint/commit/fe058a77a8d6ab00fa843e0a7b1509c566f389d3))

# [0.22.0](https://github.com/konvert7/klint/compare/v0.21.0...v0.22.0) (2026-05-27)


### Features

* **python:** make wheels version-agnostic ([65406de](https://github.com/konvert7/klint/commit/65406de24b288357dbad310c51c06e9bccc241d2))

# [0.21.0](https://github.com/konvert7/klint/compare/v0.20.0...v0.21.0) (2026-05-26)


### Features

* **python:** introduce klint Python package with wheel support and staging scripts ([1b58f6e](https://github.com/konvert7/klint/commit/1b58f6ef6f7d9c536607bd2ceac8492fbc2025d3))
* **rust:** add sonar/prefer-at rule for cleaner negative indexing ([738dd58](https://github.com/konvert7/klint/commit/738dd58eb362a44263b9977841426df2368b2adb))
* **rust:** add sonar/prefer-nullish-coalescing-assign rule for explicit nullish assignment handling ([2fd3f79](https://github.com/konvert7/klint/commit/2fd3f79f817231febe74d764b1f2eb6d89f73f1d))
* **rust:** add sonar/prefer-string-raw rule for handling escaped backslashes in string literals ([6376be3](https://github.com/konvert7/klint/commit/6376be328a6779762cb415d713a12dc2a72b3389))
* **rust:** add sonar/prefer-string-raw-regexp rule for improved RegExp template handling ([42e89a5](https://github.com/konvert7/klint/commit/42e89a5e0d219ebf4a5830bd209202ead15b8088))
* **rust:** add sonar/prefer-string-replaceall rule for improved string replacement ([f23a3c1](https://github.com/konvert7/klint/commit/f23a3c17646374024243c6fce7832eb6cccdb8f0))
* **rust:** add support for Python files in architecture rules ([65920c8](https://github.com/konvert7/klint/commit/65920c8147126672cd7838a8a6d401eaaf60fed9))
* **rust:** add support for sonar/no-single-char-class rule ([330e978](https://github.com/konvert7/klint/commit/330e9788edb769644db43f7790e5594c9ba4d303))
* **rust:** enhance architecture rules to resolve Python absolute imports ([7f5d503](https://github.com/konvert7/klint/commit/7f5d503251411eac850ee724c908a7f529fa4190))
* **rust:** enhance Rust engine to support built-in Sonar plugin defaults and reject unknown plugins ([b3d7d9f](https://github.com/konvert7/klint/commit/b3d7d9f62b8853249cc6014b50b337b229c4603d))
* **rust:** implement Python relative import handling in architecture rules ([f8ebd77](https://github.com/konvert7/klint/commit/f8ebd7712032abde4af23a996e3a92fecf1d5fb8))
* **rust:** restructure syntax module and add new rules for improved code analysis ([a3c0434](https://github.com/konvert7/klint/commit/a3c04343ad06344da1de76770cedb09ca77b1d66))

# [0.20.0](https://github.com/konvert7/klint/compare/v0.19.2...v0.20.0) (2026-05-26)


### Bug Fixes

* **dependencies:** update optional dependencies to use wildcard versioning ([c224b09](https://github.com/konvert7/klint/commit/c224b09f4b1fcde45fc7a675b77c3819c6e28710))
* **tests:** import readFileSync from node:fs in rust-engine-cli test ([9e95982](https://github.com/konvert7/klint/commit/9e95982f6f757805b7631cad058d37148a316ce1))
* **windows:** normalize paths ([3c585f9](https://github.com/konvert7/klint/commit/3c585f9f19481506bc077bf80b188c3e79854da5))


### Features

* **klint:** configure no-async-predicate ([f45f3c6](https://github.com/konvert7/klint/commit/f45f3c6c815150bd0b7cf60f5a43d88ae109cadd))
* **klint:** configure no-sync-in-async ([eaea7bf](https://github.com/konvert7/klint/commit/eaea7bf047d7a49137942ed6b80a7b0a0a3aa5c8))
* **klint:** configure sonar ([490587f](https://github.com/konvert7/klint/commit/490587f4dab50e9e2391d75b9a36feb8625369c8))
* **rust:** add 'no-sync-in-async' rule to detect synchronous calls in async functions ([efd0ecb](https://github.com/konvert7/klint/commit/efd0ecbb654948b50a9e9f6793c60d9cbac4e537))

## [0.19.2](https://github.com/konvert7/klint/compare/v0.19.1...v0.19.2) (2026-05-26)


### Bug Fixes

* **rust:** always pin native version to root version ([0ea534e](https://github.com/konvert7/klint/commit/0ea534e8c788e5b972b1f1ab9ca79d4be24de9a1))
* **tests:** mock readPackageJson to return a staged version for native binary resolution ([54b3dc5](https://github.com/konvert7/klint/commit/54b3dc547b6ffa52790d7a4ecb8f535b7e0fec45))

## [0.19.1](https://github.com/konvert7/klint/compare/v0.19.0...v0.19.1) (2026-05-26)


### Bug Fixes

* **rust:** enhance file resolution to support exclusion patterns and improve directory traversal ([8467dec](https://github.com/konvert7/klint/commit/8467dec1add0070aa272df6b1739435964675a70))

# [0.19.0](https://github.com/konvert7/klint/compare/v0.18.0...v0.19.0) (2026-05-26)


### Features

* **cli:** enhance Rust engine to support non-JSON output and improve error handling ([f4d9811](https://github.com/konvert7/klint/commit/f4d98115dc87cc1bd058041f2a2f5b749e71a487))
* **cli:** implement 'auto' engine for merging TypeScript and Rust rules ([2b0a867](https://github.com/konvert7/klint/commit/2b0a867fc77d9a38261d42231ba4a81a6e40cf59))

# [0.18.0](https://github.com/konvert7/klint/compare/v0.17.0...v0.18.0) (2026-05-26)


### Features

* **rules:** add no-consecutive-array-push rule to detect consecutive array push calls ([0bbaace](https://github.com/konvert7/klint/commit/0bbaace66fe7925a62349c0f0ad2cf9f5b74dc82))
* **rules:** add no-nested-template-literals rule with support for nested template literal detection ([c50bf60](https://github.com/konvert7/klint/commit/c50bf60d9961266c6406d8c99e7417c35d3e07de))
* **rules:** add no-unguarded-json-parse rule to detect unguarded JSON.parse calls ([99ca42a](https://github.com/konvert7/klint/commit/99ca42a2eaca08abfa464108e583e65252940f4a))

# [0.17.0](https://github.com/konvert7/klint/compare/v0.16.0...v0.17.0) (2026-05-26)


### Bug Fixes

* **rules:** normalize paths for no-string-match ([e267fbd](https://github.com/konvert7/klint/commit/e267fbd46bcb048d78a1156b5561c9c46a6a8551))


### Features

* **cli:** add support for engine selection in CLI and enhance error handling for unknown engines ([38cb989](https://github.com/konvert7/klint/commit/38cb989cf69025c6c7131a3c8a76648dd69d961d))
* introduce compare mode for safe rule support introduction in rust ([e4d72d3](https://github.com/konvert7/klint/commit/e4d72d3bd3e4d6380551785ec705d374c0467cee))
* **rust:** port no-string-match to rust ([4f118c8](https://github.com/konvert7/klint/commit/4f118c8ec4c23668ee2de4f50a6ad9ea2754b532))
* **tests:** add golden rule test cases for no-string-match rule ([4520789](https://github.com/konvert7/klint/commit/452078973394ed4b551006f572928303cad8877e))

# [0.16.0](https://github.com/konvert7/klint/compare/v0.15.2...v0.16.0) (2026-05-26)


### Bug Fixes

* **npm:** update package repo prefix ([3cbc9b4](https://github.com/konvert7/klint/commit/3cbc9b4c82318766254d8d72f461f85b8b6cbac2))


### Features

* **tests:** enhance tests for optional dependencies and CLI behavior ([1ffb37d](https://github.com/konvert7/klint/commit/1ffb37d61d988dc7a81d1525fe485b8b1237caec))

## [0.15.2](https://github.com/konvert7/klint/compare/v0.15.1...v0.15.2) (2026-05-26)


### Bug Fixes

* **npm:** add package metadata ([1df7908](https://github.com/konvert7/klint/commit/1df79087137182a85e9992afeebbe6fa5f0fdcb0))

## [0.15.1](https://github.com/konvert7/klint/compare/v0.15.0...v0.15.1) (2026-05-26)


### Bug Fixes

* **npm:** add option to skip missing packages ([6f059a0](https://github.com/konvert7/klint/commit/6f059a0ec1878fc4555664045b8ad0bd1488af89))

# [0.15.0](https://github.com/konvert7/klint/compare/v0.14.0...v0.15.0) (2026-05-26)


### Features

* **publish:** enhance native npm publishing with error handling and logging for missing packages ([7498d2e](https://github.com/konvert7/klint/commit/7498d2eaf7f23f2ee10fc9a65b70fdcae0abded9))

# [0.14.0](https://github.com/konvert7/klint/compare/v0.13.0...v0.14.0) (2026-05-26)


### Features

* **release:** implement native npm publishing and CI enhancements ([420c173](https://github.com/konvert7/klint/commit/420c1736f11aa377e34dee0e654fd0af858042a1))
* **tests:** add tests for resolving native package binaries for specific platforms ([2766f32](https://github.com/konvert7/klint/commit/2766f32db106c289e54f3065a50e48a6a0c623a8))

# [0.13.0](https://github.com/konvert7/klint/compare/v0.12.1...v0.13.0) (2026-05-25)


### Features

* **cli:** add execution time reporting to CLI output ([e015192](https://github.com/konvert7/klint/commit/e015192393be8ffb0cb278ec76b800cddb12da72))

## [0.12.1](https://github.com/konvert7/klint/compare/v0.12.0...v0.12.1) (2026-05-25)


### Bug Fixes

* **runner:** enhance directory exclusion logic and improve glob pattern matching ([5a29387](https://github.com/konvert7/klint/commit/5a29387d65663fe53eb61759283022466641ec68))

# [0.12.0](https://github.com/konvert7/klint/compare/v0.11.0...v0.12.0) (2026-05-25)


### Features

* **cli:** add debug mode for enhanced file resolution logging ([15d88a0](https://github.com/konvert7/klint/commit/15d88a084c1570a31b3e068678c0d005c02e9a2d))

# [0.11.0](https://github.com/konvert7/klint/compare/v0.10.0...v0.11.0) (2026-05-25)


### Features

* **release:** add dry-run script for native release preparation ([b798a3e](https://github.com/konvert7/klint/commit/b798a3eaada3888573823e9d91940e0843104477))
* **release:** implement custom npm release plugin and update CI configuration ([960960a](https://github.com/konvert7/klint/commit/960960a81ccccf09e9f44111ca86c902af896cf2))

# [0.10.0](https://github.com/konvert7/klint/compare/v0.9.0...v0.10.0) (2026-05-25)


### Features

* add Rust toolchain configuration and hooks for formatting, checking, and linting ([4f8ef90](https://github.com/konvert7/klint/commit/4f8ef901f2d6e1e6b75234148d2414317bfc84cf))
* **cli:** refactor Rust engine command resolution and enhance CLI error handling ([6f55885](https://github.com/konvert7/klint/commit/6f558853dd79e8e6c8e33d28bfe069ab27d82050))
* **hooks:** add pack check script to various configurations and CI workflow ([0547a55](https://github.com/konvert7/klint/commit/0547a55c1d2cbbd65d94814a0b5e5e1075611df2))
* implement architecture forbidden rules and file scanning ([81946cc](https://github.com/konvert7/klint/commit/81946cc3cfa3313891e89d9fd2f2769354df3ef1))
* initialize klint-rs crate with configuration handling and CLI ([0b4240d](https://github.com/konvert7/klint/commit/0b4240d96387335b6127dbe89705dc76c3f622d6))
* **native-binary:** add support for native binaries across platforms and implement resolution logic ([5f190d7](https://github.com/konvert7/klint/commit/5f190d7501963227c74869b87969ec3c26574217))
* **rust:** add JSX element scanning to architecture rules and enhance violation reporting ([109883e](https://github.com/konvert7/klint/commit/109883ec4d00a09b6551a6c34fa4b5a9e994cdf0))
* **rust:** add singleton rules to architecture configuration and enhance violation reporting ([04c9905](https://github.com/konvert7/klint/commit/04c9905469a19d0f788dee2b2089ca735b007cb7))
* **rust:** enhance import rules to allow type-only imports in deny mode and add corresponding tests ([54b4e3a](https://github.com/konvert7/klint/commit/54b4e3a03242060e6f143b21b72434f79ae362dc))
* **rust:** implement import rules for architecture configuration to manage import boundaries ([8814a18](https://github.com/konvert7/klint/commit/8814a184d3c3e9b3475a43e02b59e9640664ee89))
* **rust:** implement path alias resolution for TypeScript imports in architecture rules ([02a01a9](https://github.com/konvert7/klint/commit/02a01a921b6f2a1915a6b058bdd50c4b0c298152))
* **rust:** implement support for KLINT_ENGINE=rust with error handling and CLI integration ([7491640](https://github.com/konvert7/klint/commit/74916404cb75fa05f96a95fc1ded39938ab0dc1e))
* **rust:** integrate tree-sitter for TypeScript import scanning and add syntax module ([83934f0](https://github.com/konvert7/klint/commit/83934f0f22851f7ced74045627c337c99edf29d6))
* **rust:** update import rules to support allow mode with custom messages ([3ee72ba](https://github.com/konvert7/klint/commit/3ee72ba78ad782be0d30fc7058dfc57ed5a4be64))
* **tests:** add architecture rule test cases and golden fixtures for validation ([010aae8](https://github.com/konvert7/klint/commit/010aae8804ee2c2d3f440c77e91fc1303a73ed2c))
* **tests:** add native binary staging and smoke tests, update CI workflow ([e866ea7](https://github.com/konvert7/klint/commit/e866ea71b88b7a46c6674b0b3a865be518849ddc))
* **tests:** add pack check script and corresponding test for package integrity ([071d7b4](https://github.com/konvert7/klint/commit/071d7b44fe54aa1f84d062f91140f2d9bfafaaf4))
* **tests:** add rust-engine test command and integrate into CI and hooks ([c765f50](https://github.com/konvert7/klint/commit/c765f50e03105dd09beec58c1bb6407f85d3e8e8))
* **tests:** enhance architecture rule tests with Rust support and update violation cases ([bd42ab1](https://github.com/konvert7/klint/commit/bd42ab18194d8d6a121f3f60e5a0857f8c375eda))

# [0.9.0](https://github.com/konvert7/klint/compare/v0.8.0...v0.9.0) (2026-05-25)


### Features

* enhance jscpd hook with format handling and add hooks configuration ([e637ec6](https://github.com/konvert7/klint/commit/e637ec6efe2dd0ca908717e7dc6d0b3e7ecbc7b5))

# [0.8.0](https://github.com/konvert7/klint/compare/v0.7.1...v0.8.0) (2026-05-21)


### Features

* add jsx element matching ([fc63562](https://github.com/konvert7/klint/commit/fc63562460939eec01b063e98e5072cc0f9c3ce0))

## [0.7.1](https://github.com/konvert7/klint/compare/v0.7.0...v0.7.1) (2026-05-20)


### Bug Fixes

* respect glob ignore patterns ([594e243](https://github.com/konvert7/klint/commit/594e2433a53afa8e39f98433a661688517b75ce8))

# [0.7.0](https://github.com/konvert7/klint/compare/v0.6.0...v0.7.0) (2026-05-20)


### Features

* **sonar:** add meta to schema ([dbdb45f](https://github.com/konvert7/klint/commit/dbdb45f781579bf8af0e0328a0c9458eeaecb014))

# [0.6.0](https://github.com/konvert7/klint/compare/v0.5.0...v0.6.0) (2026-05-19)


### Features

* add jscpd to pre-commit hook ([16b202f](https://github.com/konvert7/klint/commit/16b202fc9115c5242a226e6ed511ae57a1a1768a))
* implement rule helpers for AST-based rule definitions ([5670607](https://github.com/konvert7/klint/commit/56706072469a834fdb3d785f73aaecd74bc5ba8d))
* integrate jscpd ([692a3ab](https://github.com/konvert7/klint/commit/692a3ab7aed83ee99dfe10830299e5c0a9cd56c9))

# [0.5.0](https://github.com/konvert7/klint/compare/v0.4.0...v0.5.0) (2026-05-19)


### Features

* extend schema ([a042e74](https://github.com/konvert7/klint/commit/a042e744ffce15903ad9992e33e4b538d9e3d3af))

# [0.4.0](https://github.com/konvert7/klint/compare/v0.3.0...v0.4.0) (2026-05-18)


### Features

* generate schema ([a5a72dd](https://github.com/konvert7/klint/commit/a5a72dd344ef5d9693bb4365fce95d8f131ce4d6))

# [0.3.0](https://github.com/konvert7/klint/compare/v0.2.0...v0.3.0) (2026-05-17)


### Features

* add agent hooks ([dedafc4](https://github.com/konvert7/klint/commit/dedafc4338701d0e0f203fce3aa7a7305800ac33))
* add help and h to open help page next to --help ([ffff2e2](https://github.com/konvert7/klint/commit/ffff2e206d356c53999d18185e73d11d31f02907))
* add klint rules for the repo itself ([3bf5061](https://github.com/konvert7/klint/commit/3bf50615b4d0f19456f5743f90fe9b068434af58))
* install klint skill ([1083ffc](https://github.com/konvert7/klint/commit/1083ffc5d911bf605de108019dfd17a06e3283a3))

# [0.2.0](https://github.com/konvert7/klint/compare/v0.1.0...v0.2.0) (2026-05-17)


### Bug Fixes

* detect correct platform-independent absolute path ([6afe6f6](https://github.com/konvert7/klint/commit/6afe6f63694c82c33d2b273b07c137ecee77a952))
* normalize windows paths ([3aa72b0](https://github.com/konvert7/klint/commit/3aa72b0a449cf9561fba68014adbd5e50d7c0020))


### Features

* initial klint package ([3747166](https://github.com/konvert7/klint/commit/3747166bd1ca1a7b215cd409d7d6f83ebe84a43c))
