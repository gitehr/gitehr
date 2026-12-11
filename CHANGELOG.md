# Changelog

All notable changes to GitEHR are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
Releases are grouped from conventional-commit messages by [git-cliff](https://git-cliff.org).

## [0.6.0] - 2026-12-11

### Bug fixes

- **verify**: Treat each Document as a whole when checking write-once (R40) ([5f44938](https://github.com/gitehr/gitehr/commit/5f44938a3da7e6e14ace158e56bff2f3c9afd132))

- **state**: Keep unrecognised fields in provenance document references (R93) ([45ecfc1](https://github.com/gitehr/gitehr/commit/45ecfc1fc20786f0597c29b2678a7ec6cbf7aa7c))

- **state**: Keep unrecognised fields in provenance and identifiers (R93) ([72b73cc](https://github.com/gitehr/gitehr/commit/72b73cc35be65c359fa72bdc8aa6c3c4c8fb2dd4))

- **store,user**: Keep unrecognised fields in the MPI and contributors file (R91) ([7328e97](https://github.com/gitehr/gitehr/commit/7328e97b65b36d6838b4e393eaa3438c9ab8e851))

- **state**: Keep unrecognised fields in every typed-state file (R91) ([ea1df1d](https://github.com/gitehr/gitehr/commit/ea1df1d66a91ef91e6184a0ff7b62ba48ec4bf43))

- **store**: Never let the template overwrite a scaffolded file (R90) ([8ed1b75](https://github.com/gitehr/gitehr/commit/8ed1b75e85f23626721e239ef829ef57b8b95a66))

- **store**: Embed the repository template so installed binaries can scaffold (R90) ([4ba5beb](https://github.com/gitehr/gitehr/commit/4ba5beb0341c49e16ffc8749efa65805864d0994))

- **mcp**: Hold state/ by descriptor in update_state writes (R74) ([d5860f0](https://github.com/gitehr/gitehr/commit/d5860f0cbef6f92cb7bbb0ab00198493f0096fd9))

- **clincalc**: Exit quietly on a closed output pipe too (R89) ([945fdfd](https://github.com/gitehr/gitehr/commit/945fdfd5180492227077b0faaaaafcd90cd67f55))

- **cli**: Exit quietly on a closed output pipe (R89) ([6899612](https://github.com/gitehr/gitehr/commit/6899612b63a6323e9b8d245d61470444ac7dd67b))

- **journal**: Keep committed entries out of draft review and show (R43) ([fd0c67e](https://github.com/gitehr/gitehr/commit/fd0c67e091de5c4b2e68ea90069cec413cc931c4))

- **journal**: Refuse to approve committed entries and keep drafts pending on failure (R43) ([ffca272](https://github.com/gitehr/gitehr/commit/ffca272dee4bff4ab64bae07dbb63ae31168afed))

- **store**: Enforce MPI identifier and merge invariants in every subcommand (R43) ([81ec6d5](https://github.com/gitehr/gitehr/commit/81ec6d517525589d0f7541b7c4afbf3dd56cce3b))

- **typed-state**: Refuse unaddressable stored ids in every family (R43) ([4964e02](https://github.com/gitehr/gitehr/commit/4964e02ae706dd8e8afc6df3c296dc22fd0598aa))

- **observations**: Reject blank optional fields and padded ids at load (R43) ([d622b89](https://github.com/gitehr/gitehr/commit/d622b89dfdde6457b8b806d56d25318c88f6c733))

- **typed-state**: Show provenance in the human show views (R43) ([4a2674f](https://github.com/gitehr/gitehr/commit/4a2674f20fc2909ec9672e24d0bbbc06b34917f6))

- **typed-state**: Accept only exact YYYY-MM-DD dates (R43) ([d6de083](https://github.com/gitehr/gitehr/commit/d6de0836b933e6ff9bf3b5802662eff353ff0aaf))

- **demographics**: Keep the journal narrative when a note is given (R43) ([ae43c26](https://github.com/gitehr/gitehr/commit/ae43c26c3a4c7f740db34492ab48c96b0635c938))

- **typed-state**: Refuse repeat corrections and name the record in journal entries (R43) ([108b93e](https://github.com/gitehr/gitehr/commit/108b93e9d6d248601972010699ca37b860749c38))

- **plugin**: Find plugins from a deleted working directory ([4b7fa00](https://github.com/gitehr/gitehr/commit/4b7fa00999df0f3c0b79f7f532e9b23e8fbc28e4))

- **plugin**: List only plugins that dispatch would run (R43) ([dcf1e71](https://github.com/gitehr/gitehr/commit/dcf1e718d60ae2f510278778488c6bc056a85f59))

- **journal**: Roll back an entry whose commit fails, in every caller (R43) ([5af074b](https://github.com/gitehr/gitehr/commit/5af074b9f6bda2b0ccee150436ffb04aeeb93aaa))

- **document**: Make multi-Document add all-or-nothing (R43) ([453f17a](https://github.com/gitehr/gitehr/commit/453f17a8d7157d7a073485f22e667ae56263c8b8))

- **clincalc**: Record clincalc 0.5.0 as the calculation engine version ([c2cdfff](https://github.com/gitehr/gitehr/commit/c2cdfff9ec987ea6650300e6a0fbe513a79ec9f0))

- **release**: Let the crates publish skip versions already published ([0934b91](https://github.com/gitehr/gitehr/commit/0934b916e5a9b362087d4e2a577d54753f1d43f8))

### CI / dependencies

- **deps**: Bump the routine-minor-and-patch group across 1 directory with 5 updates ([2758804](https://github.com/gitehr/gitehr/commit/27588040166935f9d6bd61eda81fd541d84c0087))

- **deps**: Bump the routine-minor-and-patch group with 2 updates ([95e11f3](https://github.com/gitehr/gitehr/commit/95e11f343e81e9dcf4f6ddd791849f694eca1779))

- **deps**: Bump taiki-e/install-action ([d33651e](https://github.com/gitehr/gitehr/commit/d33651e0c9c1375d21f4dce22b713ff25720cce5))

- **deps**: Bump the routine-minor-and-patch group with 5 updates ([#274](https://github.com/gitehr/gitehr/issues/274)) ([5bc8c2c](https://github.com/gitehr/gitehr/commit/5bc8c2cd3b864cddb29bc7bc062f434b54dd7cb5))

- **deps**: Bump taiki-e/install-action ([#273](https://github.com/gitehr/gitehr/issues/273)) ([15da122](https://github.com/gitehr/gitehr/commit/15da12228aaacaec3ee1c6c140e9e58661762fc9))

- **deps**: Bump clincalc from 0.4.0 to 0.5.0 ([8ce6af1](https://github.com/gitehr/gitehr/commit/8ce6af1ea839343414288584b5a327141b875706))

- **deps**: Bump the routine-minor-and-patch group across 1 directory with 3 updates ([e084454](https://github.com/gitehr/gitehr/commit/e08445470b6c9d6036254ca362193ddaddd052e3))

- **deps**: Bump the routine-minor-and-patch group with 5 updates ([0bfeea8](https://github.com/gitehr/gitehr/commit/0bfeea8d01aa16ef95e741620322cd3d8691ec46))

- **deps**: Bump taiki-e/install-action ([006b7e0](https://github.com/gitehr/gitehr/commit/006b7e0dd57aa9866c65ad773b1ac6257225bc46))

### Chores

- **deps-dev**: Bump @types/react ([#275](https://github.com/gitehr/gitehr/issues/275)) ([6292d6e](https://github.com/gitehr/gitehr/commit/6292d6eff16e97359d19acb4b3975446b5ec90ea))

### Documentation

- **spec**: Propose an OMOP research export plugin (R92) ([82d8c9b](https://github.com/gitehr/gitehr/commit/82d8c9b045556db275a462f4498b11c07434ceb8))

- **spec**: Record the journal audit and pending drafts in readers as Q8 (R43) ([9db4a70](https://github.com/gitehr/gitehr/commit/9db4a707dbec0c29b5363bf3af6b6f20a7c56fcd))

- **spec**: Record the store audit and GITEHR_MPI_PATH as Q7 (R43) ([1afd2d1](https://github.com/gitehr/gitehr/commit/1afd2d1d81650dd9253eaf8237449a8d43d4c9f2))

- **spec**: Record provenance display and lifecycle dates as Q4 and Q5 ([31766d0](https://github.com/gitehr/gitehr/commit/31766d07c5e85f6e972229e4fd5395f55ab5c239))

- **spec**: Record the store init initial-commit gap as Q3 ([9e00155](https://github.com/gitehr/gitehr/commit/9e00155b65e02f26e247cfd513962ea267d42051))

- **roadmap**: Record the medications audit and missing genesis entry (R43) ([13ef41a](https://github.com/gitehr/gitehr/commit/13ef41ad59856bb112c15238575c68e98ee6ef5a))

### Features

- **verify**: Report changed Documents as write-once violations (R40) ([6b3a75d](https://github.com/gitehr/gitehr/commit/6b3a75de702f2ea47e09b23afe4a291d887930b6))

- **brand**: Add the v2 logo and wordmark ([67c4203](https://github.com/gitehr/gitehr/commit/67c420315fa5a86ea98d413a4edbf41494d14c00))

- **gui**: Show family history in the record view (R88) ([9688949](https://github.com/gitehr/gitehr/commit/968894950cc6e3546ddabfd66d35132092945c52))

- **state**: Add typed family-history state (R88, #84) ([787e234](https://github.com/gitehr/gitehr/commit/787e2346dbb26d25894883a72003b6232a808ed1))

### Refactor

- **mcp**: Write state through rustix instead of raw libc (R74) ([4a57dee](https://github.com/gitehr/gitehr/commit/4a57deeddf85de8f8dd0897279b711f72b174bb4))

- **typed-state**: Use the date validate_date returns ([01467a5](https://github.com/gitehr/gitehr/commit/01467a56cd9b1ef8622b91a9b1585fc7f0fdfd85))

- **plugin**: Resolve listed plugins with the dispatch lookup (R43) ([128a7b4](https://github.com/gitehr/gitehr/commit/128a7b436eac8d338bb9f775e1c1f0121615afbc))

### Styling

- **gui**: Tidy family-history card wiring ([f11937a](https://github.com/gitehr/gitehr/commit/f11937a38d9259e8aa38cdb10347b0216729a53b))

## [0.5.0] - 2026-11-22

### Bug fixes

- **release**: Build Apple Silicon on a current macOS runner ([6d47c0c](https://github.com/gitehr/gitehr/commit/6d47c0cf907192d66c5260a4473629cdfd3a44d5))

- **release**: Keep version bumps from re-resolving dependencies ([52c5ebd](https://github.com/gitehr/gitehr/commit/52c5ebd49bffcff029f31ce68e2506b5227dfe5d))

- **state**: Resolve --file from the invocation directory (R43) ([88f9f17](https://github.com/gitehr/gitehr/commit/88f9f170e632b5643b14372d8dd6457e77999b81))

- **user**: Stop disabled contributors authoring new entries (R43) ([15bceab](https://github.com/gitehr/gitehr/commit/15bceab98c470f9162f9c9f262ceb99e8ada3f4f))

- **state**: Commit typed state together with its journal entry (R43) ([2138cd2](https://github.com/gitehr/gitehr/commit/2138cd2d73173f0f234fcb3e26766be8f0750420))

- **document**: Commit Documents together with their journal entry (R43) ([fc1cdff](https://github.com/gitehr/gitehr/commit/fc1cdff09ad205109fd5090664f9b32f5e26d4ea))

- **completions**: Clarify shell setup ([73f9390](https://github.com/gitehr/gitehr/commit/73f9390011526d4903791ff7b61d5318f4c41141))

- **mcp**: Refuse symlinked state/journal paths on MCP writes (R74) ([941b26c](https://github.com/gitehr/gitehr/commit/941b26c44b200bccc1da799ad4fa34e134dad764))

- **docs**: Clarify transport extraction context ([458e2a0](https://github.com/gitehr/gitehr/commit/458e2a056c23bd26b0550851c3455c0949157ef1))

- **docs**: Clarify GUI Store creation and allergy status ([6b17b2d](https://github.com/gitehr/gitehr/commit/6b17b2d514cb43510d1d7582032a88c832b40d79))

- **docs**: Correct troubleshooting context guidance ([6cc8167](https://github.com/gitehr/gitehr/commit/6cc81670d50defe93e8d576d5cc31ab96f1cf18b))

- **gui**: Align Mantine peer requirements ([8d931ee](https://github.com/gitehr/gitehr/commit/8d931eec8c4091509e615d83623114df41d590ab))

- **journal**: Harden MCP draft review paths (R86) ([190ec92](https://github.com/gitehr/gitehr/commit/190ec92a63477c1a668440755a7ad666f90a3bbd))

- **upgrade**: Preflight control-file symlinks ([3e14ebd](https://github.com/gitehr/gitehr/commit/3e14ebd0575603c721be37903dcb81adfe1cce41))

- **clincalc**: Record upgraded engine version ([39e51c3](https://github.com/gitehr/gitehr/commit/39e51c391b1ef727ec8d88a8822d8f27a3527037))

- **mcp**: Reject dangling journal symlinks ([eee8b13](https://github.com/gitehr/gitehr/commit/eee8b132134366b4e55fb88659e1d81b47d726de))

- **mcp**: Reject symlinked read paths ([99deb4c](https://github.com/gitehr/gitehr/commit/99deb4ca44972d2c8728073a4392ec0487697804))

- **gui**: Resolve compatible Tauri internals ([ceed978](https://github.com/gitehr/gitehr/commit/ceed978a49d94c7c7f16b25ded66389609b7b1ea))

### CI

- Test Ubuntu 26.04 runner ([677cf34](https://github.com/gitehr/gitehr/commit/677cf3452a4ff915e55d4af25ab93828791b93f2))

- Use current WebKit driver package ([a147654](https://github.com/gitehr/gitehr/commit/a147654cd4c0af98c69af057c620d41f6af9a002))

### CI / dependencies

- **deps**: Bump the routine-minor-and-patch group with 2 updates ([29ed77f](https://github.com/gitehr/gitehr/commit/29ed77f9cc0266772696aa7efc6147b28ad37092))

- **deps**: Update GUI dependencies ([afd7866](https://github.com/gitehr/gitehr/commit/afd78661f409f7b747657a23464a7d58c262e57f))

- **deps**: Update taiki install action ([0f63f1f](https://github.com/gitehr/gitehr/commit/0f63f1fed3aea9233240e26ea68727a4be7551e6))

- **deps**: Bump flate2 ([2027752](https://github.com/gitehr/gitehr/commit/2027752bc1711f1c72d9134dd775c71be82c16ad))

- **deps**: Bump the routine-minor-and-patch group across 1 directory with 2 updates ([39c4482](https://github.com/gitehr/gitehr/commit/39c4482dde42974c528e0bb1630e06f5a5eedb9e))

- **deps**: Bump the github-actions-minor-and-patch group with 4 updates ([308e767](https://github.com/gitehr/gitehr/commit/308e767f7845089f86727a6e9c5ddc629977e3f4))

- **deps**: Bump the routine-minor-and-patch group with 2 updates ([62ea05f](https://github.com/gitehr/gitehr/commit/62ea05f144a027f6ae1ba19963979ce0f29b41e3))

- **deps**: Bump clincalc from 0.3.4 to 0.4.0 ([3b3d340](https://github.com/gitehr/gitehr/commit/3b3d340469e9be709c94f22fb00f4baaa757c07b))

- **deps**: Bump the routine-minor-and-patch group across 2 directories with 7 updates ([e630b82](https://github.com/gitehr/gitehr/commit/e630b82d1d5d71365109ed136b5f368dba0cee5f))

- **deps**: Bump taiki-e/install-action ([2612e52](https://github.com/gitehr/gitehr/commit/2612e523a643f04c3009d4225ee1a173efd86bda))

- **deps**: Bump the routine-minor-and-patch group across 1 directory with 4 updates ([56b3496](https://github.com/gitehr/gitehr/commit/56b34969244b39727ed7197076cdea836c6e7dc4))

### Chores

- **deps-dev**: Bump the routine-minor-and-patch group across 2 directories with 5 updates ([7e48a88](https://github.com/gitehr/gitehr/commit/7e48a8876aa35798ba42a7dcc9f787440c80e918))

- **deps-dev**: Bump the routine-major group across 1 directory with 4 updates ([d6b3d98](https://github.com/gitehr/gitehr/commit/d6b3d98cbba371715e7c3f2312931c684a912a1e))

### Documentation

- **completions**: Align docs and spec with runtime behaviour (R43) ([e01a543](https://github.com/gitehr/gitehr/commit/e01a5430786bbb8489caf9c18b1308d06b964be3))

- **mcp**: Describe best-effort audit drafts ([c406bee](https://github.com/gitehr/gitehr/commit/c406beec42b2bf5d68db178ddfae471efeb1d458))

- **mcp**: Clarify state write safety limits ([cf0088d](https://github.com/gitehr/gitehr/commit/cf0088d40bf5db9b33f51b1940e321e0c53f696e))

- **transport**: Align docs and spec with runtime behaviour (R43) ([14cea78](https://github.com/gitehr/gitehr/commit/14cea7800a1b0c9d66a37c44aa05c14fdf6b48ac))

- **safety**: Document controls in practice ([83aba7e](https://github.com/gitehr/gitehr/commit/83aba7e2470f63c48c85b2c652a7088e13aa817d))

- Align GUI walkthroughs with shipped interface (R44) ([0b96792](https://github.com/gitehr/gitehr/commit/0b967928afc765261c7047ce57fdcfcf9da67e4b))

- Add CLI troubleshooting page (R44) ([773a0cf](https://github.com/gitehr/gitehr/commit/773a0cfb5b96b9b030ff6ba1e38b3983df66b59a))

- Audit remote command behaviour against docs (R43) ([00a28af](https://github.com/gitehr/gitehr/commit/00a28af09914195ceab5192c939c9b73e3a36f9a))

- Track custody and MCP safety gaps ([67d8670](https://github.com/gitehr/gitehr/commit/67d867033e624d2836642f29a94686347e5e7c89))

- Align version and upgrade docs with runtime behaviour (R43) ([a16e32d](https://github.com/gitehr/gitehr/commit/a16e32dae0880de336cd7791e72a1f3094f3072a))

- Describe config show output and set-store behaviour (R43) ([b9da785](https://github.com/gitehr/gitehr/commit/b9da785248f2738eb7f19de3453d1a03afede164))

- Clarify encryption marker behaviour (R43) ([ffec9ba](https://github.com/gitehr/gitehr/commit/ffec9bab5cd2aca2e270b5b99c1139c53bd8925d))

- Align encrypt/decrypt docs and specs with runtime behaviour (R43) ([dec0132](https://github.com/gitehr/gitehr/commit/dec0132ddfb8afa270452532cd7eff624d979ead))

- Correct gitehr status encryption description (R43) ([ef4da76](https://github.com/gitehr/gitehr/commit/ef4da760e5d6464ebd7a37b55a4419f780509b7f))

- **roadmap**: Correct R43 audit scope ([bc751e6](https://github.com/gitehr/gitehr/commit/bc751e6c7d4d99e6d240feb8eac48472c9238728))

- **roadmap**: Record completed R43 argument-value audit ([c09f1ae](https://github.com/gitehr/gitehr/commit/c09f1ae2ed47ea84e299d355d2aa7af14f8d99b7))

- List accepted conditions add values (R43) ([66a83b1](https://github.com/gitehr/gitehr/commit/66a83b1083bb935e891869e63dc40505b5ad74e8))

### Features

- **mcp**: Add journal extract resource (R65) ([896bc6c](https://github.com/gitehr/gitehr/commit/896bc6c12e17c593ac7e81f84ef48c8166eabe76))

- **mcp**: Add read-only extract_journal_entry tool (R65) ([1107254](https://github.com/gitehr/gitehr/commit/110725425819640e6f1f65044b81207b54bcc10a))

### Tests

- **gui**: Fail e2e setup when the tauri build fails ([ecebb68](https://github.com/gitehr/gitehr/commit/ecebb687dd69f906ecd9bbffda65d19238c8e376))

- **import**: Preserve unrelated staged work ([8f0f6d5](https://github.com/gitehr/gitehr/commit/8f0f6d53e89a8e79c68f377c5a3172a77d888bdd))

- **mcp**: Gate symlink test on Unix ([6491388](https://github.com/gitehr/gitehr/commit/649138810fc4deacbfb28b73dc71f885457bfd0b))

- **gui**: Scope E2E patient open control ([484b085](https://github.com/gitehr/gitehr/commit/484b0855338fee8bf64f2327358367751be5d887))

## [0.4.1] - 2026-10-19

### CI / dependencies

- **deps**: Use published medical-markdown ([5c30861](https://github.com/gitehr/gitehr/commit/5c3086126aa3173d5f540e5755b98ad20202ad96))

- **deps**: Bump the github-actions-minor-and-patch group with 3 updates ([884ef4f](https://github.com/gitehr/gitehr/commit/884ef4f03643ce2f49917e4c72d5047f82438a5f))

## [0.4.0] - 2026-10-19

### Bug fixes

- **mcp**: Keep read-only tools repository-safe ([2a6412c](https://github.com/gitehr/gitehr/commit/2a6412c3882db729d6e9b4f6c0f0cd980e65b28b))

- **journal**: Use canonical Medical Markdown parser ([f072efa](https://github.com/gitehr/gitehr/commit/f072efac83bbb93aba62a8775c8a2fc04fd757df))

- **verify**: Fail closed on Git check errors ([53524a4](https://github.com/gitehr/gitehr/commit/53524a4a4c41d3cf618a433cc4ab9b5039b7e19d))

- **gui**: Declare mantine runtime dependencies ([b836d99](https://github.com/gitehr/gitehr/commit/b836d997d03de17733334f1db56fe6f0f472795f))

- **verify**: Parse Git status paths safely ([0dd3a49](https://github.com/gitehr/gitehr/commit/0dd3a498ff6f53927036bb10b7a2d9422b0516dd))

- **provenance**: Support directory document references ([2caecc0](https://github.com/gitehr/gitehr/commit/2caecc0b8989838cb5c68bff51cc06bbc8a3201e))

- **cli**: Require provenance source type ([fcf803c](https://github.com/gitehr/gitehr/commit/fcf803c27a0d7c236d1d48dac865942067ab989a))

- **acquisitions**: Cite the correct SAR basis ([4d1da47](https://github.com/gitehr/gitehr/commit/4d1da47219d310786026ae100058f4f119fd398a))

- **state**: Safely persist calculator results ([80ff93e](https://github.com/gitehr/gitehr/commit/80ff93e23c6b4b7ec4137ab3a10100798a6181a3))

- **gui**: Report legacy encryption marker accurately ([50756b0](https://github.com/gitehr/gitehr/commit/50756b0dc2344579270950a4d1072a637e328b17))

- **security**: Describe legacy marker accurately ([62105cf](https://github.com/gitehr/gitehr/commit/62105cf799b5a6e45b9877686a5f78a74058f905))

- **mcp**: Reject unenforced configuration ([f21af41](https://github.com/gitehr/gitehr/commit/f21af4147668ea032cbe1a285d82b62b2ae73b7e))

- **acquisitions**: Start the response clock when the request is sent ([0b01c29](https://github.com/gitehr/gitehr/commit/0b01c299759e733e680fa6e5e86ea1068f9363a4))

- **docs**: Link the Python client by URL, not a relative path ([569bb4d](https://github.com/gitehr/gitehr/commit/569bb4d8e9e2dd32aa4af42475c37cbfa2e31ee9))

- **mcp**: Refuse marked repositories without claiming encryption ([0ed17b4](https://github.com/gitehr/gitehr/commit/0ed17b4ee95ea67da6b1acec54fe98835e2e50d9))

- **mcp-client**: Run the client in CI, and stop it hanging ([cd8d227](https://github.com/gitehr/gitehr/commit/cd8d2275be069351f0b9dabda328cdd563d38915))

- **gui**: Keep drafts and loaded data with the right patient ([f8f2203](https://github.com/gitehr/gitehr/commit/f8f220316915936afda4b61e5eff54a3c7a9fe33))

- **scripts**: Give demo records impossible names ([275543c](https://github.com/gitehr/gitehr/commit/275543c67c323a271661a6c499e9244c70ce7e95))

- **transport**: Enforce that every template directory is archived ([8d312e1](https://github.com/gitehr/gitehr/commit/8d312e1e531d52485a8e0de465fe491a6e7f77dc))

- **import**: Reject an unusable document whitelist ([5c781bf](https://github.com/gitehr/gitehr/commit/5c781bf5aa83d63c3a590f2baa6181226ef8b0a3))

- **observations**: Preserve correction context and validate inputs ([7da2b27](https://github.com/gitehr/gitehr/commit/7da2b2715ae5a276c3a35f223c5c18ca043b5550))

- **conditions**: Validate clinical state and harden persistence ([54c4275](https://github.com/gitehr/gitehr/commit/54c4275f7d77505853c625c7dc30b174b039f9c5))

- **mcp**: Harden prompt safety and protocol ([4041715](https://github.com/gitehr/gitehr/commit/404171572dbd86c280cc32a4f9cb24cbbb8f7e93))

- **ci**: Repair auto-tag workflow calls ([894d413](https://github.com/gitehr/gitehr/commit/894d4131502759bd5e6060c4aeeed1849a9231f0))

- **medications**: Harden typed-state mutations ([cb33e80](https://github.com/gitehr/gitehr/commit/cb33e808f5b267027ec920536022807e32ca7a8c))

- **ci**: Pin zizmor 1.29.0 - 1.30.0 not yet in install-action 2.86.7 ([01975ee](https://github.com/gitehr/gitehr/commit/01975ee096fa67f34135fe0ddb144afa014aa69f))

- **template**: Seed placeholder READMEs in openehr subdirectories ([8e3bc41](https://github.com/gitehr/gitehr/commit/8e3bc414179c38b5f698a230665c7d34ffe70957))

- **mcp**: Refuse symlinked Documents in the new documents/imaging resources ([116ad25](https://github.com/gitehr/gitehr/commit/116ad25060d35d32a605c4eb38a610e8ffd0fd85))

- **security**: Reject symlinks in transport/upgrade repo-local paths ([a15ebf8](https://github.com/gitehr/gitehr/commit/a15ebf836e61a6c0acff1f98d45b126123a5c912))

- **gui-e2e**: Click Add via DOM; CI viewport intercepted the point-click ([5be5945](https://github.com/gitehr/gitehr/commit/5be59458455a46390c6072bb81690a5511bc7192))

- **gui-e2e**: Repair the with-repo harness and specs for the current GUI ([e255c4f](https://github.com/gitehr/gitehr/commit/e255c4f43c0b693f74d67da6533f152867654082))

- **gui-e2e**: Match the current no-repo instruction copy ([e04535d](https://github.com/gitehr/gitehr/commit/e04535df6814aa6c8d26512f19faabd0f272735f))

- **gui**: Align tauri runtime family with the pinned tauri crate ([3c757d6](https://github.com/gitehr/gitehr/commit/3c757d6cea487c7151b2c2471299c19cf3a14f8d))

- **mcp**: Refuse to serve an invalid or encrypted repository ([88a7ec8](https://github.com/gitehr/gitehr/commit/88a7ec8ef9e6b48a9e0366ac7b3a89467b3f9d28))

- **gui**: Pin @tauri-apps npm packages to the versions of the Rust crates ([9ab91f1](https://github.com/gitehr/gitehr/commit/9ab91f1f0d49b811785209316206703b70d49dac))

- **transport**: Refuse --encrypt until transport encryption exists ([0dc53bc](https://github.com/gitehr/gitehr/commit/0dc53bc548dceead61971d30d51ea4c732f7eb24))

- **cli**: Stop encrypt claiming encryption; harden git_add; note MCP traversal fix in docs ([82e7012](https://github.com/gitehr/gitehr/commit/82e7012434e3a472d5926daec4955d9ecfd80784))

- **mcp**: Reject path traversal in resource reads and update_state ([2d17868](https://github.com/gitehr/gitehr/commit/2d17868dbd41a9bbc1bd9a7385f55a0fe87d355e))

- **docs**: Align calculator validation references ([217a268](https://github.com/gitehr/gitehr/commit/217a2680a5a647155b9f06291828cf4fff65280d))

- **ci**: Correct Rust toolchain action pin ([b635a85](https://github.com/gitehr/gitehr/commit/b635a8511f0d03ac818b9ed821c4e20272505d12))

- **release**: Make Homebrew install test non-blocking and allow manual crate publish ([d38dfc9](https://github.com/gitehr/gitehr/commit/d38dfc9bc53685fecc788dc3d8c0fad56927418b))

### CI

- Update install action ([dd40230](https://github.com/gitehr/gitehr/commit/dd40230535038041fec641d919713fe8d48dc21d))

- Replace dtolnay/rust-toolchain with plain rustup ([743a039](https://github.com/gitehr/gitehr/commit/743a0392dae3900b811ac9c2278ce83185077920))

- Add AUR publish job (R55); fix zizmor findings; upgrade to 1.30 ([e100f7a](https://github.com/gitehr/gitehr/commit/e100f7a86695833dde367ca8c4c4f47280747fec))

- **release**: Publish AUR package updates on release (R55) ([f61d1b6](https://github.com/gitehr/gitehr/commit/f61d1b659d77bd434d16d7c2e941adc24154e9d5))

- **gui**: Install gui/ node_modules so the tauri build can run in e2e job ([44b6402](https://github.com/gitehr/gitehr/commit/44b64026c933ef3e10cc9e0f1e01e6f5a5e9a81a))

- **gui**: Run the GUI e2e suite on GitHub Actions ([b325bdb](https://github.com/gitehr/gitehr/commit/b325bdbc122b955c566cf43ea5d26260608594c8))

### CI / dependencies

- **deps**: Update install action ([2252fe1](https://github.com/gitehr/gitehr/commit/2252fe144628a3833f55ebbc227c109da5f258af))

- **deps**: Bump taiki-e/install-action ([821034c](https://github.com/gitehr/gitehr/commit/821034cc6108ff2c8d82dc126392207197f12ad1))

- **deps**: Bump the routine-minor-and-patch group with 3 updates ([85ed5cc](https://github.com/gitehr/gitehr/commit/85ed5cc477145ffaf573b3c60f9cfea541d7bd1d))

- **deps**: Refresh GUI dependencies ([1664e4a](https://github.com/gitehr/gitehr/commit/1664e4ae6dd90a18ad0aa5fe3f16f2147eaba5df))

- **deps**: Bump the routine-minor-and-patch group across 1 directory with 4 updates ([c955f5a](https://github.com/gitehr/gitehr/commit/c955f5ad799d059bd76e60272724d25281259590))

- **deps**: Bump taiki-e/install-action ([d8227bd](https://github.com/gitehr/gitehr/commit/d8227bdfde097ca7f9022b20a680a5300b8260dd))

- **deps**: Bump the routine-minor-and-patch group across 2 directories with 8 updates ([#200](https://github.com/gitehr/gitehr/issues/200)) ([3bd6c95](https://github.com/gitehr/gitehr/commit/3bd6c95f9715663ea35ebea3f21dc59e40483b91))

- **deps**: Bump taiki-e/install-action ([#199](https://github.com/gitehr/gitehr/issues/199)) ([1f4f973](https://github.com/gitehr/gitehr/commit/1f4f973cbd6beaafa8bde14b3447cec6b7a8d62d))

- **deps**: Bump rand in the routine-minor-and-patch group ([#198](https://github.com/gitehr/gitehr/issues/198)) ([ce2f9ed](https://github.com/gitehr/gitehr/commit/ce2f9ed55a4b441847c5ec4ca12d76859e043eb0))

- **deps**: Bump the routine-minor-and-patch group across 2 directories with 8 updates ([#191](https://github.com/gitehr/gitehr/issues/191)) ([011e485](https://github.com/gitehr/gitehr/commit/011e485d38cbe8b3a1364dca700405a6c9c9339e))

- **deps**: Bump the routine-minor-and-patch group with 2 updates ([#190](https://github.com/gitehr/gitehr/issues/190)) ([a02c48b](https://github.com/gitehr/gitehr/commit/a02c48b18be31fa9d43df4a91b407173163898ee))

- **deps**: Bump taiki-e/install-action ([#189](https://github.com/gitehr/gitehr/issues/189)) ([846bcbe](https://github.com/gitehr/gitehr/commit/846bcbed00e8d3c3f10b83f109c3dfe2393701c0))

- **deps**: Bump the github-actions-minor-and-patch group with 2 updates ([#186](https://github.com/gitehr/gitehr/issues/186)) ([9bfc226](https://github.com/gitehr/gitehr/commit/9bfc226e78ce7a338efc1d7808de5a67d6b66cc7))

- **deps**: Bump the routine-minor-and-patch group with 2 updates ([#187](https://github.com/gitehr/gitehr/issues/187)) ([4be72a9](https://github.com/gitehr/gitehr/commit/4be72a9523706d12f38b3a2c44b993f1f0413a13))

- **deps**: Bump taiki-e/install-action ([#178](https://github.com/gitehr/gitehr/issues/178)) ([3d25627](https://github.com/gitehr/gitehr/commit/3d2562774a45c240802f521bce3c70749e91fe9c))

- **deps**: Bump base64 from 0.22.1 to 0.23.1 ([#177](https://github.com/gitehr/gitehr/issues/177)) ([1a6e176](https://github.com/gitehr/gitehr/commit/1a6e176c04567641aac888dd54c42551e2c61bbf))

- **deps**: Bump the routine-minor-and-patch group with 2 updates ([#176](https://github.com/gitehr/gitehr/issues/176)) ([7c0a3a7](https://github.com/gitehr/gitehr/commit/7c0a3a796a8c63623708a9a51e39ccf9441e5c2b))

- **deps**: Group npm updates into one PR; explain the group-by trap ([637fa68](https://github.com/gitehr/gitehr/commit/637fa68e533fae6ddda5864fa50fc3c1370e0e25))

- **deps**: Consolidate the @wdio dev-dependency bumps into one update ([e07feaa](https://github.com/gitehr/gitehr/commit/e07feaa1e7c0a2ffdd077e9d6370703de59768f8))

- **deps**: Ignore @tauri-apps npm bumps while Rust crates are =-pinned ([0dadcf5](https://github.com/gitehr/gitehr/commit/0dadcf50542cc6aebbd2c35ba1d1c53e20d85ff5))

- **deps**: Bump @tauri-apps/plugin-opener in /gui ([54e624c](https://github.com/gitehr/gitehr/commit/54e624cd1e2746a723cc552f1257afbd2fedbc16))

- **deps**: Bump taiki-e/install-action ([cbf5f02](https://github.com/gitehr/gitehr/commit/cbf5f0288fd2c060a01fd9057e5d83e4ae69c7d1))

- **deps**: Bump the routine-minor-and-patch group with 2 updates ([c9ce3d5](https://github.com/gitehr/gitehr/commit/c9ce3d5e6276a6c9c6070307557321d08612cbe5))

- **deps**: Bump uuid in the routine-minor-and-patch group ([#146](https://github.com/gitehr/gitehr/issues/146)) ([57dc04a](https://github.com/gitehr/gitehr/commit/57dc04ac7fc9d8af1e71554677651d5540c97106))

- **deps**: Bump taiki-e/install-action ([#147](https://github.com/gitehr/gitehr/issues/147)) ([1d49b24](https://github.com/gitehr/gitehr/commit/1d49b24ed8756303d1580879706d590fc967c8a7))

- **deps**: Bump the github-actions-minor-and-patch group with 2 updates ([#145](https://github.com/gitehr/gitehr/issues/145)) ([68fb0f7](https://github.com/gitehr/gitehr/commit/68fb0f789760cb0907597899e49f3cdd608d403b))

- **deps**: Update WebdriverIO Mocha framework ([27616b5](https://github.com/gitehr/gitehr/commit/27616b53cc1c91671636be49dfa0c3ef932ada78))

- **deps**: Update WebdriverIO CLI ([13d1e2a](https://github.com/gitehr/gitehr/commit/13d1e2aa29f6e4c626be3dc5e5823a649cb10b6e))

- **deps**: Bump serial_test from 3.5.0 to 4.0.1 ([564f48d](https://github.com/gitehr/gitehr/commit/564f48d6e619e0fb2387edba59a7ed4ed5fa306b))

- **deps**: Bump @tabler/icons-react in /gui ([fb4ecc5](https://github.com/gitehr/gitehr/commit/fb4ecc5713bc374c3e6b6a89ea5d7f29244b5d04))

- **deps**: Bump taiki-e/install-action ([0a08a51](https://github.com/gitehr/gitehr/commit/0a08a516cf89a92c5aa39569e44dc8e33ac6690f))

- **deps**: Bump the routine-minor-and-patch group across 1 directory with 2 updates ([e63cfbb](https://github.com/gitehr/gitehr/commit/e63cfbbb5ce429f4f2270d962e6c2042687127da))

- **deps**: Update stale npm dependencies ([ee2f43b](https://github.com/gitehr/gitehr/commit/ee2f43b1509dd3069cb53701f44e9ca08c606d95))

- **deps**: Bump the routine-minor-and-patch group with 2 updates ([#123](https://github.com/gitehr/gitehr/issues/123)) ([7f93bdb](https://github.com/gitehr/gitehr/commit/7f93bdbb2425bee550ec9ffa9e0174c9989f8ea7))

- **deps**: Bump taiki-e/install-action ([#124](https://github.com/gitehr/gitehr/issues/124)) ([f705cc8](https://github.com/gitehr/gitehr/commit/f705cc8c327f6ac98373fa1079ba4547745223b4))

- **deps**: Bump actions/setup-python from 6.3.0 to 7.0.0 ([#119](https://github.com/gitehr/gitehr/issues/119)) ([b5ba786](https://github.com/gitehr/gitehr/commit/b5ba7863da811988259502d9f0791b22cbbe59c8))

- **deps**: Bump actions/checkout ([f10cc67](https://github.com/gitehr/gitehr/commit/f10cc67431669d5e96b45356800cb55def66ae14))

- **deps**: Bump @tabler/icons-react in /gui ([d6953d7](https://github.com/gitehr/gitehr/commit/d6953d75a4b32354123e5254a565a464d9ddf6b5))

- **deps**: Bump @tauri-apps/plugin-dialog in /gui ([28215b3](https://github.com/gitehr/gitehr/commit/28215b3538494be10f3e97b0f3446824510a2504))

- **deps**: Bump react-dom in /gui ([2b27233](https://github.com/gitehr/gitehr/commit/2b27233b4b1a015a7d56a29114c35f5c04fe1f33))

- **deps**: Bump @tabler/icons-react in /gui ([#109](https://github.com/gitehr/gitehr/issues/109)) ([37da62c](https://github.com/gitehr/gitehr/commit/37da62c000e707aaf67dbcfef1827c9a06527d1d))

- **deps**: Bump @tauri-apps/api in /gui ([#110](https://github.com/gitehr/gitehr/issues/110)) ([560c93a](https://github.com/gitehr/gitehr/commit/560c93af26a8d59371c283eb65247448e39aad9a))

- **deps**: Bump @tauri-apps/plugin-dialog in /gui ([#111](https://github.com/gitehr/gitehr/issues/111)) ([0cce7ff](https://github.com/gitehr/gitehr/commit/0cce7ff0fcd6981175bc033f248af30680e8aded))

- **deps**: Bump @tauri-apps/plugin-opener in /gui ([#112](https://github.com/gitehr/gitehr/issues/112)) ([d59a634](https://github.com/gitehr/gitehr/commit/d59a634b4408dc6384bb45c3fc6acc89485ea0e1))

- **deps**: Bump react in /gui ([#113](https://github.com/gitehr/gitehr/issues/113)) ([a07ba1b](https://github.com/gitehr/gitehr/commit/a07ba1b7fe761c772e0f5bd6260350e00c94d533))

### Chores

- **deps-dev**: Bump the routine-minor-and-patch group across 1 directory with 4 updates ([3aee367](https://github.com/gitehr/gitehr/commit/3aee367b0882019c105cd1a6d0a4eef0ff352998))

- **deps-dev**: Bump the routine-minor-and-patch group across 2 directories with 5 updates ([#188](https://github.com/gitehr/gitehr/issues/188)) ([c38204b](https://github.com/gitehr/gitehr/commit/c38204b8faeb8d0796ea8cd99b2b13603515796b))

- Ignore Python bytecode from s/ scripts ([5181d02](https://github.com/gitehr/gitehr/commit/5181d02b88ff4ee0c7b1d7cee4fb554f2a29f7cb))

- **deps-dev**: Bump @types/react-dom ([#179](https://github.com/gitehr/gitehr/issues/179)) ([c036b8a](https://github.com/gitehr/gitehr/commit/c036b8a21c6e97edb0a10d1bc585a0da2ff622c2))

- Prune .gitignore to what this repo's tooling actually produces ([e17218d](https://github.com/gitehr/gitehr/commit/e17218d8be1281b98430a0f60f863a083c4831b7))

- **dist**: Land R57 Scoop manifest, R55 PKGBUILD; scope R54 blockers ([34bd76c](https://github.com/gitehr/gitehr/commit/34bd76c86a77254322fa51cdf93cf24d172fb02d))

- **gui**: Major dependency bump - Mantine 9, vite 8, plugin-react 6, TS 7 ([dc39559](https://github.com/gitehr/gitehr/commit/dc3955905d9e5d90e94679679e0c6a7c8da2fbf3))

- **deps-dev**: Bump @wdio/spec-reporter in /gui/e2e ([7fcb9fd](https://github.com/gitehr/gitehr/commit/7fcb9fde7d03e053d471f062cf3d130a83167012))

- **deps-dev**: Bump @types/react-dom in /gui ([d2fb643](https://github.com/gitehr/gitehr/commit/d2fb6439fbf086b9c2653c28258aa763657a0de1))

- **deps-dev**: Bump @tauri-apps/cli in /gui ([98bb892](https://github.com/gitehr/gitehr/commit/98bb892f2647c35cefabe68e4ba1a50d0501258b))

- Rename personal notes dir to .private ([98d73c6](https://github.com/gitehr/gitehr/commit/98d73c64022e08c54c845c8b5066f8bd3d6dea74))

- **deps-dev**: Bump @wdio/spec-reporter in /gui/e2e ([#138](https://github.com/gitehr/gitehr/issues/138)) ([7e76936](https://github.com/gitehr/gitehr/commit/7e76936c8258668a695e13a09a71bfe41420f75d))

- **deps-dev**: Bump @types/react-dom in /gui ([#126](https://github.com/gitehr/gitehr/issues/126)) ([fb1ca7b](https://github.com/gitehr/gitehr/commit/fb1ca7b0d28961737f7b9fac0205f48efecb0fdf))

- **deps-dev**: Bump @wdio/cli in /gui/e2e ([#127](https://github.com/gitehr/gitehr/issues/127)) ([1387017](https://github.com/gitehr/gitehr/commit/13870177d679df0ac40feafe5dfd2997a73f5a8b))

- **deps-dev**: Bump @wdio/mocha-framework in /gui/e2e ([#129](https://github.com/gitehr/gitehr/issues/129)) ([3b2d46f](https://github.com/gitehr/gitehr/commit/3b2d46f438a06a8b8d795c0a7404406b475e807c))

- **deps-dev**: Bump @tauri-apps/cli in /gui ([d9dda36](https://github.com/gitehr/gitehr/commit/d9dda369442c65796631bc6938a5523025790a69))

### Documentation

- **spec**: Add missing --document-ref to medications and vaccinations; record flag audit (R43) ([9335d49](https://github.com/gitehr/gitehr/commit/9335d49c90ad4d78bcceafcd1ca3fc575d2724ef))

- **agents**: Remove completed issue queue entries ([b5e86a5](https://github.com/gitehr/gitehr/commit/b5e86a5415dfad4c1e055579d253794e3c2c0a2e))

- **journal**: List drafts with active commands ([f435e54](https://github.com/gitehr/gitehr/commit/f435e542f87d99909c867c3f50e50f8caee3f1e3))

- Align CLI overview and journal spec with runtime commands (R43) ([c4a638b](https://github.com/gitehr/gitehr/commit/c4a638b85f01747a0a1f16796b7fa308c0febf9d))

- Scope provenance rollout status ([4deba30](https://github.com/gitehr/gitehr/commit/4deba30618737a59599104a5fbc9bad149df6cee))

- Clarify provenance rollout status ([9b65eeb](https://github.com/gitehr/gitehr/commit/9b65eebb8f1886712dc1bbfd78430ca1933dd08c))

- **security**: Stop overstating unimplemented encryption/signing (R82) ([3abfef4](https://github.com/gitehr/gitehr/commit/3abfef450d2a0386e7ca809c86310607c629a170))

- **roadmap**: Mark R47 done — long-term strategic considerations already documented ([b28633e](https://github.com/gitehr/gitehr/commit/b28633e2ffdfa707621392bc9855ce0d04da81b4))

- **spec**: Add primary intent and improvement review ([25ca978](https://github.com/gitehr/gitehr/commit/25ca97837f7025d0182b937c353e25f69958dcfe))

- **agents**: Refresh overnight task queue; add R31, note coordination ([fa4a0a3](https://github.com/gitehr/gitehr/commit/fa4a0a3f47155971ffe52d74c67dcdf25e982c9e))

- **agents**: Add overnight-agent task queue pointer ([d5e3422](https://github.com/gitehr/gitehr/commit/d5e34221dd9fe2cb3ee843682ad988852b24d047))

- **roadmap**: Tick R23 - GUI e2e green in CI ([b7ccf22](https://github.com/gitehr/gitehr/commit/b7ccf221cdc33e9b6c7507b8bc92b18c31730ea9))

- **mcp**: Drop stale no-sanitisation caveat superseded by R73/R74 ([7c3b752](https://github.com/gitehr/gitehr/commit/7c3b752c05d25c69d29f3a6305a86cfd8ea0cbc3))

- **roadmap**: Record security review findings R78-R80 and update R77 audit scope ([eedb11c](https://github.com/gitehr/gitehr/commit/eedb11c80a9e9f7986daa085238b2b1e48e63e68))

- **mcp**: Document unsanitised path handling and journal search filter ([a9d7034](https://github.com/gitehr/gitehr/commit/a9d7034bd2c552faeb6d0fe5357a41d62fa52da6))

- **mcp**: Add API reference and fix inaccurate URI/security claims ([0d0e2fa](https://github.com/gitehr/gitehr/commit/0d0e2fad8b8f3ba330e511243f6f2370a690c22c))

- **clincalc**: Add validation references and wire into nav ([90f4a4f](https://github.com/gitehr/gitehr/commit/90f4a4fd5c5603b4c54b420d3604de607777546c))

- **about**: Add acknowledgements page ([b364673](https://github.com/gitehr/gitehr/commit/b364673ce02681c6389257a35b98cac8a7391df6))

- **spec**: Close command-reference gaps in the CLI overview ([9fd8137](https://github.com/gitehr/gitehr/commit/9fd81378ccd45fcd317f5d4b36e4bdcab30f86a9))

- **roadmap**: Remove completed Open Wearables evaluation ([bb04ce6](https://github.com/gitehr/gitehr/commit/bb04ce6fa02d54d6d0d14ab28700b879acd46419))

- **roadmap**: Remove completed self-hoster onboarding item ([7fe8c8f](https://github.com/gitehr/gitehr/commit/7fe8c8fd4fd0c3bf3f013f63223a299c9a2b281e))

- **design**: Publish patient-mediated extraction position statement (R59) ([15abcf4](https://github.com/gitehr/gitehr/commit/15abcf405110f072e8ba8552044ed55b896b823e))

- **roadmap**: Evaluate Open Wearables for streamed vitals integration (R71) ([d2f901f](https://github.com/gitehr/gitehr/commit/d2f901f45beb6bbe4846dceeaf82a844fc05bfd4))

- **site**: Make families, carers, and pet owners first-class homepage audiences ([4543243](https://github.com/gitehr/gitehr/commit/4543243bdd5a798204d06de6f9b7f6cad6fbfd49))

### Features

- **mcp**: Add read-only check_repository_policy tool (R30) ([9bf2dd1](https://github.com/gitehr/gitehr/commit/9bf2dd192daf3daf5b12d2509013436952e7c642))

- **journal**: Add read-only Medical Markdown extraction command (R65) ([62ba378](https://github.com/gitehr/gitehr/commit/62ba3780c568ecb87360806cb00c9410627ed1c0))

- **verify**: Flag journal entries added out of timestamp order (R40) ([1f883f0](https://github.com/gitehr/gitehr/commit/1f883f02e324064c68ed9e05e23a1000e455650a))

- **verify**: Detect upstream divergence and forced updates (R40) ([4abe6c3](https://github.com/gitehr/gitehr/commit/4abe6c352e578738d196530e447da60e35752496))

- **verify**: Add client-side append-only journal check (R40) ([1c794ac](https://github.com/gitehr/gitehr/commit/1c794ac2e4f3577886107e35d44b25a56f440c9a))

- **provenance**: Add document_ref to typed-state provenance (R60) ([7512cf4](https://github.com/gitehr/gitehr/commit/7512cf4a60f6c28972dc3b570220dd10733a8c61))

- **cli**: Add optional provenance block to medications add (R60 part 1) ([61eefeb](https://github.com/gitehr/gitehr/commit/61eefeb4c78a9cb961d84b401955134012207938))

- **acquisitions**: Add SAR letter template generator (R60) ([482c221](https://github.com/gitehr/gitehr/commit/482c22136cffe5e249c6c0048cd09d0433b5dea4))

- **clincalc**: Store latest calculation results (R26) ([911e7ca](https://github.com/gitehr/gitehr/commit/911e7caa6b63b36467faa5f2616288c0b68e19c8))

- **clincalc**: Add external recording plugin ([52e09fe](https://github.com/gitehr/gitehr/commit/52e09fe44938f3df3c087e7d8589876fdf1d4620))

- **mcp**: Add .gitehr/mcp.json configuration (R35) ([73fcaca](https://github.com/gitehr/gitehr/commit/73fcacad513d2cd807e11ac9f9a2b3d3f2956036))

- **cli**: Add gitehr acquisitions register (R60 part 2) ([ccfe162](https://github.com/gitehr/gitehr/commit/ccfe16291f940a7cfeae36f44194a5b7292c309c))

- **mcp**: Re-check encryption status on every MCP request (R34) ([941fa52](https://github.com/gitehr/gitehr/commit/941fa523336673e4bd7e674d83355b8e15845851))

- **mcp**: Add a Python MCP client library for testing (R39) ([ae8bd0a](https://github.com/gitehr/gitehr/commit/ae8bd0ad0cfcb54a49751ab51097181be44921e6))

- **gui**: Show the typed clinical state the CLI already holds ([50f2bbe](https://github.com/gitehr/gitehr/commit/50f2bbec1749b8f5de1bb68fe233cc071691dd30))

- **gui**: Page back through the whole journal ([41004f5](https://github.com/gitehr/gitehr/commit/41004f560fd023bc10d31f604d067a8d641774a8))

- **scripts**: Add s/demo-store for synthetic demo records ([2697942](https://github.com/gitehr/gitehr/commit/2697942cb488c303a89fa3a3e6f7f145818b35bb))

- **observations**: Add `gitehr observations`: typed observation state (R61) ([c24b601](https://github.com/gitehr/gitehr/commit/c24b6018db145a073c0a4a39aa04acf69f6c87c1))

- **mcp**: Implement MCP prompt templates (R31) ([6beae1e](https://github.com/gitehr/gitehr/commit/6beae1e45d5923b2a7630cba14eb39cd1ccfba9c))

- **medications**: Add gitehr medications typed-state command (R61/#84) ([daa9247](https://github.com/gitehr/gitehr/commit/daa9247c4d38eafe28e94e2fbf7fe0ceccba32f6))

- **mcp**: MCP journal writes are drafts pending human approval (ADR-0007) ([dfc03a8](https://github.com/gitehr/gitehr/commit/dfc03a8301eb3ba24c50a758a34ea5de50a3e936))

- **mcp**: Add audit logging for MCP tool calls (R33) ([74b91a4](https://github.com/gitehr/gitehr/commit/74b91a4f5279e0c3f98d87d22a5e18678ca53a35))

- **mcp**: Implement the add_journal_entry tool for real (R30) ([a314764](https://github.com/gitehr/gitehr/commit/a3147645ba96d1740dc4a0875abfb962341c1a65))

- **mcp**: Add documents and imaging resource handlers ([d6ef888](https://github.com/gitehr/gitehr/commit/d6ef88835743c7fc48970d8ea15c3dd667198860))

- **store**: Add identifier operations search, link, unlink, merge, path ([cd746d9](https://github.com/gitehr/gitehr/commit/cd746d90df62c2652aab33e6c0dd15eb9e6e7ed0))

### Refactor

- **journal**: Reuse structured extraction ([301c77b](https://github.com/gitehr/gitehr/commit/301c77b4849d8caceef62810a1dcfc67c210dd52))

### Tests

- **verify**: Cover backdated journal history ([f3ed2c2](https://github.com/gitehr/gitehr/commit/f3ed2c2c063521780ae807eccc046d3f4254c693))

## [0.3.6] - 2026-07-22

### Bug fixes

- **docs**: Repair root-owned generated site and cache before preview ([abc196d](https://github.com/gitehr/gitehr/commit/abc196da1138a669d2f8083ffe7f4057699f04f5))

### CI

- Align workflows with house-style security and crates.io Trusted Publishing ([3eb9dab](https://github.com/gitehr/gitehr/commit/3eb9dabc44d5c5d9946b63564e7d6e2a1760cc83))

- **release**: Publish and test Homebrew formulae ([8cc6604](https://github.com/gitehr/gitehr/commit/8cc66042528ba842c46c9ffa88d101958a8ebde8))

### CI / dependencies

- **deps**: Bump clap from 4.6.2 to 4.6.3 ([#107](https://github.com/gitehr/gitehr/issues/107)) ([802c999](https://github.com/gitehr/gitehr/commit/802c999cbea17527cb75bd3ca7b0ad292c74e971))

- **deps**: Bump tokio from 1.53.0 to 1.53.1 ([#108](https://github.com/gitehr/gitehr/issues/108)) ([a04bee5](https://github.com/gitehr/gitehr/commit/a04bee548381ccd3171acf909837fccfb5b1db78))

### Documentation

- **roadmap**: Remove completed items, reorder, and add spec gaps ([e869bfb](https://github.com/gitehr/gitehr/commit/e869bfbf50117ca95daaf672b0076de5aaafda4a))

- **adr**: Multiple Stores are a GUI concern (ADR-0006) ([914a9f0](https://github.com/gitehr/gitehr/commit/914a9f01aed08556cb52d055c6e4f89f39e41582))

- **install**: Lead with tabbed prebuilt binary options and OS icons ([7da1d59](https://github.com/gitehr/gitehr/commit/7da1d59b140188e5461552fc805624f95c8a866d))

## [0.3.5] - 2026-07-20

### Bug fixes

- **release**: Skip unavailable Homebrew publisher ([4d6f787](https://github.com/gitehr/gitehr/commit/4d6f7870c062d4333b84d3c195dd43c85ce228ab))

## [0.3.4] - 2026-07-20

### Bug fixes

- **release**: Defer Homebrew publishing ([0e0dca8](https://github.com/gitehr/gitehr/commit/0e0dca84b50498744098e499a9e38170e368a1da))

## [0.3.3] - 2026-07-20

### Bug fixes

- **release**: Generate WiX installer metadata ([bd1dd3c](https://github.com/gitehr/gitehr/commit/bd1dd3c11f4481954a6e2176e83d70d634bc2448))

## [0.3.2] - 2026-07-20

### Bug fixes

- **docs**: Run Zensical as the caller ([4a1e810](https://github.com/gitehr/gitehr/commit/4a1e810c9633188b3cc0531c0ae5020502001147))

- **mcp**: Remove unavailable journal verifier ([286f524](https://github.com/gitehr/gitehr/commit/286f52477e8d59ac2d67b867953f5a144abc8d22))

- **store**: Require an empty store root ([d2e1866](https://github.com/gitehr/gitehr/commit/d2e1866b86ef30a8defec19e10ebf19bea450949))

- **clincalc**: Rename calculator plugin ([1136fd4](https://github.com/gitehr/gitehr/commit/1136fd4157fef99e160bf949ae9cc3fae88416dc))

- **cli**: Make command help discoverable ([afe8036](https://github.com/gitehr/gitehr/commit/afe80363881d32a2292e5d14e9ca875b4863b78a))

- **docs**: Clean site before zensical builds ([07732c6](https://github.com/gitehr/gitehr/commit/07732c606718706aa24f4fb3f71c354ba301d582))

### CI

- **release**: Publish gitehr to crates.io ([98136f9](https://github.com/gitehr/gitehr/commit/98136f9a15c581fab93af0e4ea6e43059ad90385))

- **release**: Restore house-style release flow ([2c54171](https://github.com/gitehr/gitehr/commit/2c54171b77a9138280f9c20cb778fb476b1498e7))

### CI / dependencies

- **deps**: Bump dtolnay/rust-toolchain ([#104](https://github.com/gitehr/gitehr/issues/104)) ([8fb2ddc](https://github.com/gitehr/gitehr/commit/8fb2ddcffbf59aaff3ab49c81ae7837f809a1f8a))

- **deps**: Bump toml from 1.1.2+spec-1.1.0 to 1.1.3+spec-1.1.0 ([#103](https://github.com/gitehr/gitehr/issues/103)) ([f3d19de](https://github.com/gitehr/gitehr/commit/f3d19de2e4bcfc64a703eac604d50b6d31bbbdce))

- **deps**: Bump uuid from 1.23.4 to 1.23.5 ([#101](https://github.com/gitehr/gitehr/issues/101)) ([4602a51](https://github.com/gitehr/gitehr/commit/4602a51f139bf6721cf00dc5b08d3826024548c3))

- **deps**: Bump regex from 1.12.4 to 1.13.0 ([#99](https://github.com/gitehr/gitehr/issues/99)) ([1116f47](https://github.com/gitehr/gitehr/commit/1116f4762e3f927b202fae29f9211148cae9f9b4))

- **deps**: Bump clap_complete from 4.6.5 to 4.6.7 ([#97](https://github.com/gitehr/gitehr/issues/97)) ([38a629e](https://github.com/gitehr/gitehr/commit/38a629e9bc80ccfa9a7f611738e5fc29c5e65f3e))

- **deps**: Bump rand from 0.10.1 to 0.10.2 ([#96](https://github.com/gitehr/gitehr/issues/96)) ([e8648b3](https://github.com/gitehr/gitehr/commit/e8648b3d2bfc33b85e6ce68388af5eca24bdf54e))

### Chores

- **gui**: Sync version metadata ([3053ed7](https://github.com/gitehr/gitehr/commit/3053ed78405fcf08b873f78b6917d2ee154605d0))

### Documentation

- Add Common objections page covering concurrent edits, ACID, and GDPR erasure ([7d44339](https://github.com/gitehr/gitehr/commit/7d44339ee09412ee8b5f75b01676c9716425eecd))

- **roadmap**: Focus outstanding distribution work ([30f13a9](https://github.com/gitehr/gitehr/commit/30f13a94a93be2ffe946475eae435e8bfb5e62a2))

- **import**: Propose NHS App extraction ([fdf932f](https://github.com/gitehr/gitehr/commit/fdf932f7e13af336ffdd6bd783a8adbe36fb4391))

- **design**: Add archival and query boundaries ([988d621](https://github.com/gitehr/gitehr/commit/988d62196bc513f6011cec7d6d17d3221327a309))

- **journal**: Correct Git integrity guarantees ([d08677c](https://github.com/gitehr/gitehr/commit/d08677ccc38d924d13b68701ad0773372a7dc698))

- **design**: Illustrate interoperability scaling ([e0159e9](https://github.com/gitehr/gitehr/commit/e0159e95df56010c052c18131e704d13ec364094))

- **design**: Explain agent-readable records ([35cb036](https://github.com/gitehr/gitehr/commit/35cb03652780fd54d5eb305422469e24ee6cafad))

- **spec**: Draft condition and provenance models ([7a37a4c](https://github.com/gitehr/gitehr/commit/7a37a4ca13e597381f6d79da048ded7f9c8d57ae))

### Features

- **state**: Add typed vaccinations ([f4a2b85](https://github.com/gitehr/gitehr/commit/f4a2b8520bc6cc4a2add0ba0df3ee736565225ed))

- **gui**: Attach documents and show patient state ([86b3995](https://github.com/gitehr/gitehr/commit/86b399542886618e5429ce4a8d53cce40c803a81))

- **state**: Add typed demographics and allergies ([701b2cc](https://github.com/gitehr/gitehr/commit/701b2cc5a094838408280069900cbd4cd9a73c80))

- **document**: Attach multiple documents per entry ([29bdab4](https://github.com/gitehr/gitehr/commit/29bdab48fbd066e16dd66d25acc3c8570e656b71))

### Merge

- Integrate origin main ([36cfbf6](https://github.com/gitehr/gitehr/commit/36cfbf600b7dc2ec6c6260b59096fb2475da2b14))

## [0.3.1] - 2026-06-29

### Chores

- Release v0.3.0 ([57087be](https://github.com/gitehr/gitehr/commit/57087bea8df2c51347150d17e5368068955c194b))

## [0.3.0] - 2026-06-29

### CI / dependencies

- **deps**: Bump anyhow from 1.0.102 to 1.0.103 ([4f14bc8](https://github.com/gitehr/gitehr/commit/4f14bc87e29b62e84713768a4866866c8e87bdda))

- **deps**: Bump Swatinem/rust-cache ([9a91b1e](https://github.com/gitehr/gitehr/commit/9a91b1e1881ea7cf555a5a5bf479cc3b8dc4c4b5))

- **deps**: Bump toml from 0.9.12+spec-1.1.0 to 1.1.2+spec-1.1.0 ([7235514](https://github.com/gitehr/gitehr/commit/7235514cda5eb5fb432e1bce0617bd62ed2956c0))

### Chores

- Release v0.3.0 ([1dc076e](https://github.com/gitehr/gitehr/commit/1dc076ea59deea1480465b86d322adc48c292c5b))

### Features

- **cli**: Add completions installer ([c28f282](https://github.com/gitehr/gitehr/commit/c28f28233fd084349a94ce31855e1628024dd4b7))

## [0.2.2] - 2026-06-28

### Bug fixes

- **ci**: Satisfy clippy for config ([f58eada](https://github.com/gitehr/gitehr/commit/f58eada0cba2f7ab29d71ac5f05ccf6bd1b7ccd8))

### Chores

- Release v0.2.2 ([caf75b7](https://github.com/gitehr/gitehr/commit/caf75b7fd0a331596b49e13c9f59ea74cb129292))

### Documentation

- **mcp**: Describe mcp as gitehr server mode ([d54a25f](https://github.com/gitehr/gitehr/commit/d54a25f82f2416f410639f8cdc0abe85b685aef8))

### Features

- **config**: Add default store config ([219590c](https://github.com/gitehr/gitehr/commit/219590c3f3b7b7513694ffa25057e47809b48b57))

### Refactor

- **mcp**: Fold server into gitehr binary ([8849620](https://github.com/gitehr/gitehr/commit/884962082b7a98dd0dea61c4356c6ce3849178fd))

## [0.2.1] - 2026-06-27

### Bug fixes

- **release**: Detach unpublished package deps temporarily ([6c2ee90](https://github.com/gitehr/gitehr/commit/6c2ee90e9a680403ad8fef8f88cb57f7830632bb))

- **gui**: Align desktop app with store-first CLI ([eec9068](https://github.com/gitehr/gitehr/commit/eec9068d183e82e1dc0e3ef4967e9d3a30894fdc))

- **gui**: Resolve committed conflict markers in package-lock.json ([08a0277](https://github.com/gitehr/gitehr/commit/08a0277b09c9dfdba7fdeb14b5104aaaa89b1df8))

### Build

- Track gui/src-tauri/Cargo.lock too ([c817a2b](https://github.com/gitehr/gitehr/commit/c817a2bd19e656de5003af260606f6fc547f6751))

- Track Cargo.lock for reproducible builds ([3eb84f9](https://github.com/gitehr/gitehr/commit/3eb84f9bd9f80d83327cbaaa6b2f2202c5795666))

### CI

- **release**: Fix release-plz repo activation ([44707c2](https://github.com/gitehr/gitehr/commit/44707c2d7de5956d4e3a56d6ff6a41c3dd696931))

- **release**: Make release-plz canonical ([d13dc65](https://github.com/gitehr/gitehr/commit/d13dc6579ad79480abeacc809c7d1622c2f8e118))

- Trial release-plz for automated version, changelog, and releases ([47e8345](https://github.com/gitehr/gitehr/commit/47e8345a4c83ad3fa14f7ca3e04368bb2549721c))

### CI / dependencies

- **deps**: Bump actions/setup-python from 6.2.0 to 6.3.0 ([#79](https://github.com/gitehr/gitehr/issues/79)) ([c081e3c](https://github.com/gitehr/gitehr/commit/c081e3cb4001df2f8340d8e7d2c6ce179abaaa7e))

### Documentation

- Fix the Zensical build (move PDF extracts out of docs/, fix dead anchors) ([591ce4c](https://github.com/gitehr/gitehr/commit/591ce4cef5a3b21359a12ddf2b8f98d2c9fd1a6d))

- Retarget everything at `gitehr store` after init removal (ADR-0005) ([42808f6](https://github.com/gitehr/gitehr/commit/42808f6e26b53348d7b37d46e8fac60e5566509e))

- **spec**: ADR-0005 - GitEHR is Store-first ([ab7ada4](https://github.com/gitehr/gitehr/commit/ab7ada4e83b86a67c49c5fe92683e5a788420337))

- **cli**: Document the import command; roadmap a built-in OCR import feature ([3a34d93](https://github.com/gitehr/gitehr/commit/3a34d93446f9a5c07c5fbc36d88b690c98da0636))

### Features

- **cli**: Collapse journal entry creation into one `journal add` **[breaking]** ([2c395a3](https://github.com/gitehr/gitehr/commit/2c395a309695a7b67f27e2f1ebd28acb661675a8))

- **cli**: Remove top-level `gitehr init` (ADR-0005, part 3) **[breaking]** ([4b86c82](https://github.com/gitehr/gitehr/commit/4b86c829aa59b4ab404a7632da0e523d8330621e))

- **cli**: Store/repo context detection + auto-target (ADR-0005, part 2) ([3f284fc](https://github.com/gitehr/gitehr/commit/3f284fcd7e482e90a4d431094d25c3df6bc38adc))

- **cli**: Store-first store commands (ADR-0005, part 1) ([98cfedf](https://github.com/gitehr/gitehr/commit/98cfedf7bc55b7b9ced1f9bb249f3c6cb3a99797))

- **cli**: Add import command for journal entries and documents ([#76](https://github.com/gitehr/gitehr/issues/76)) ([fab0271](https://github.com/gitehr/gitehr/commit/fab0271238b442c52e3ad3b1022cb0a40feaa8a8))

### Refactor

- **cli**: Alias `contributor` to `user`; sync docs + roadmap ([a84b999](https://github.com/gitehr/gitehr/commit/a84b99945685b4661035bf6618a11df69293797a))

- **cli**: Flatten `gitehr server` into top-level `user` and `store` ([f0c32ab](https://github.com/gitehr/gitehr/commit/f0c32ab600d7b37c2a6557b856ebfab79f6fd297))

## [0.2.0] - 2026-06-25

### Bug fixes

- **docs**: Actually hide the homepage nav under the modern theme variant ([f674335](https://github.com/gitehr/gitehr/commit/f67433560b7c3b6b12193c13a58884ddb85f5c14))

- **docs**: Stop the nav sidebar overlapping the homepage hero ([f0078b7](https://github.com/gitehr/gitehr/commit/f0078b7fa1062955560040eb216da5f87870af55))

### Build

- **deps**: Complete the calc dep repoint to public pacharanero/calc ([ce7caef](https://github.com/gitehr/gitehr/commit/ce7caeffd5c6e5b0b55b622b30a2560629d3f2cb))

- **deps**: Point calc dependency at the public pacharanero/calc repo ([8ef89b4](https://github.com/gitehr/gitehr/commit/8ef89b4456ee3976e8ec2265441a7b62ce8fb45a))

- **calc**: Consume calc-cli/calc-core as a git dep on gitehr/tools ([8dcc56f](https://github.com/gitehr/gitehr/commit/8dcc56fbc689a698d10783715eae5178a21edd00))

### CI

- Add fmt/clippy/test workflow ([34bee0d](https://github.com/gitehr/gitehr/commit/34bee0dd9f46505a817fa68f6be8647eedebc4a4))

### CI / dependencies

- **deps**: Bump which from 8.0.3 to 8.0.4 ([#68](https://github.com/gitehr/gitehr/issues/68)) ([7b0ba25](https://github.com/gitehr/gitehr/commit/7b0ba258966260badd9cce4ce795f03a13817e9f))

- **deps**: Bump tar from 0.4.44 to 0.4.46 ([#67](https://github.com/gitehr/gitehr/issues/67)) ([8136901](https://github.com/gitehr/gitehr/commit/813690108067ad0377c41760c6633b6fd6313d9f))

- **deps**: Bump regex from 1.12.3 to 1.12.4 ([#66](https://github.com/gitehr/gitehr/issues/66)) ([1969460](https://github.com/gitehr/gitehr/commit/1969460669eb8e4ecae7812ed13dfaadc3ef20ad))

- **deps**: Bump actions/checkout from 6.0.3 to 7.0.0 ([afc5042](https://github.com/gitehr/gitehr/commit/afc504228a27083a0828eb4b80450c6ff158d583))

- **deps**: Bump sha2 0.10 -> 0.11 ([a207729](https://github.com/gitehr/gitehr/commit/a207729e38d15efce1bb1fd3ef34c6c44811406c))

- **deps**: Bump chrono, uuid, which, serial_test (patch) ([f116f95](https://github.com/gitehr/gitehr/commit/f116f959749100873fc5c1db81b56d1c61dda437))

- **deps**: Apply pending Dependabot updates ([3ca345e](https://github.com/gitehr/gitehr/commit/3ca345e56b2f3b8e484a51bfdde1e3881422b869))

### Chores

- Untrack Cargo.lock ([c89e4ac](https://github.com/gitehr/gitehr/commit/c89e4ac818170cef4f9afc4a82aca8ba417ec0a1))

- **license**: Add SPDX headers to cli/mcp sources and s/ scripts ([95a355f](https://github.com/gitehr/gitehr/commit/95a355fc046b2f0ec9bc9265b0807a53ff13cea2))

- Bump version to 0.2.0 ([43725ec](https://github.com/gitehr/gitehr/commit/43725ec503f8971caf74215a43638dece5f220c1))

- Clear restructure warnings and apply rustfmt ([e5beb10](https://github.com/gitehr/gitehr/commit/e5beb1061fa5fad85a1b7d86d4b66dcbe1ba7160))

### Documentation

- **journal**: Rewrite spec to match the current command surface ([cce2b9c](https://github.com/gitehr/gitehr/commit/cce2b9c7ace39a8a2446329722284a050551b752))

- **journal**: Document LATEST relative entry reference syntax ([#75](https://github.com/gitehr/gitehr/issues/75)) ([217e5e4](https://github.com/gitehr/gitehr/commit/217e5e4fdf2d87c617abac71f0ffe5543de35a94))

- Add Stonebraker rebuttal + DB-vs-files evidence; roadmap gittuf review ([9a905bb](https://github.com/gitehr/gitehr/commit/9a905bb69bd4c9904d70cb31e27228dd79609b81))

- Add database-vs-files reference PDFs + extracted markdown + analysis note ([6d722c3](https://github.com/gitehr/gitehr/commit/6d722c39efa70cfac6d25cc3f3db1907e0431ed7))

- **spec**: Fold docs/.todo.md points into the spec/ files; remove the scratch list ([02cd585](https://github.com/gitehr/gitehr/commit/02cd585cb38c50563ac1fa4dca508cd0d6bed385))

- **calc**: Update calculator list for the complete library + proprietary tools ([9b96622](https://github.com/gitehr/gitehr/commit/9b9662261d854d063eda2b9d15318737a8bc58f6))

- **roadmap**: Mark the 50-tool calculator library complete ([0309262](https://github.com/gitehr/gitehr/commit/0309262d9e7427b693481113577858b688fe51d8))

- **spec**: Design Medical Markdown integration; ADR-0004 derived structured data ([f520ac5](https://github.com/gitehr/gitehr/commit/f520ac58621be2b6e7e254215ea6d68e148a2cd4))

- **spec**: Add encryption-at-rest research doc; move ADRs to spec/ ([8f0fd39](https://github.com/gitehr/gitehr/commit/8f0fd39be59dae6b3a7d2ff12be17690a7cc5e6f))

### Features

- **cli**: Add Git-style $PATH plugin extensibility ([c393ee3](https://github.com/gitehr/gitehr/commit/c393ee3d9fcfb2680dab7f6ddd48dbdb604aea02))

- **s**: Add s/lint ([6f92f22](https://github.com/gitehr/gitehr/commit/6f92f222488be0d719086c005037aaf10e058afb))

- **s**: Add s/test ([47f8b3e](https://github.com/gitehr/gitehr/commit/47f8b3e135ade84c23bfb596151cd6fd86ddcecb))

- **s**: Add s/size disk-footprint report ([65c3673](https://github.com/gitehr/gitehr/commit/65c36739270aee6bda4b75f8ffcea7cd9a5c1323))

- **calc**: Add QRISK3 and QFracture (LGPL, validated against ClinRisk) ([65d3d51](https://github.com/gitehr/gitehr/commit/65d3d517627345d5d43e617f621c1c487ac3535c))

- **calc**: Add Gleason, NPI, CHALICE, KDIGO CKD-risk, GRACE, EuroSCORE II ([4103da3](https://github.com/gitehr/gitehr/commit/4103da331fcadedde0b51372a41c16584d97dec8))

- **calc**: Add Padua, UKELD, NHFS, BODE, ABPI, Waterlow; CFS + LANSS stubs ([51a29d0](https://github.com/gitehr/gitehr/commit/51a29d0e537a284b7b8678be936bcd7d93ab0744))

- **calc**: Add DAS28, uACR, SOFA, HEART, TIMI, Child-Pugh, MELD; MUST stub ([518d2d0](https://github.com/gitehr/gitehr/commit/518d2d0b3ccfc9b09ca0341b8dcca5d244dc7eb9))

- **calc**: Add NEWS2, CURB-65, Wells DVT/PE, HAS-BLED, ABCD2, qSOFA, 4AT ([c03a94f](https://github.com/gitehr/gitehr/commit/c03a94f662eed4dcfc66483dd9c2b080c15f0fde))

- **calc**: Add AUDIT-C, AUDIT, EPDS, IPSS, AMTS, MRC Dyspnoea; CAT stub ([33fde7c](https://github.com/gitehr/gitehr/commit/33fde7c0693de4f3f1390b2a53f6749dc894b840))

- **calc**: Protest stubs for proprietary / licence-locked calculators ([2d3ab05](https://github.com/gitehr/gitehr/commit/2d3ab05504d1478321d1c73ddc1a214dd765d5c7))

- **calc**: Add CHA2DS2-VASc with the full input-definition treatment ([d786ff3](https://github.com/gitehr/gitehr/commit/d786ff3d89b9c4c2ff9111555017de0984f6dcab))

- **calc**: Require a distribution licence + evidence URL per calculator ([f6ed566](https://github.com/gitehr/gitehr/commit/f6ed566ef768dc958bbc084e9ad5d956f4d89cd3))

- **calc**: Add eGFR (CKD-EPI 2021) and FIB-4 calculators ([5f044eb](https://github.com/gitehr/gitehr/commit/5f044eb1e54cf43f170d6d264b08f539a3c19cd9))

- **calc**: Add PHQ-9 and GAD-7; design input-definition system; calc docs ([15e3187](https://github.com/gitehr/gitehr/commit/15e318792abdda42660fc87f367994a0d8d3b029))

- **calc**: Replace per-calculator flags with one JSON template surface ([4152d24](https://github.com/gitehr/gitehr/commit/4152d243bbd399eb5f762ba4f93332813123be27))

- **calc**: Wire clinical calculators into gitehr CLI and MCP server ([caffc75](https://github.com/gitehr/gitehr/commit/caffc75692774e54d850a7d4d313735647692fe5))

- **document**: Human-readable Document store linked from journal entries ([094f1bc](https://github.com/gitehr/gitehr/commit/094f1bc5f0712a55afc31d67a0cd9ba9c93e3449))

### Refactor

- **mpi**: Rename "Master Patient Index" to "Main Patient Index" ([522a0d2](https://github.com/gitehr/gitehr/commit/522a0d2776ec21929673270e76b1f9ed5a2292b6))

- **calc**: Move clinical calculators out to the gitehr/tools repo ([926ed58](https://github.com/gitehr/gitehr/commit/926ed58c288da2d4745a9ea014dc518a8fa4a78e))

### Styling

- Clear clippy warnings so the workspace passes -D warnings ([157264d](https://github.com/gitehr/gitehr/commit/157264d8aacfcd77e28baa1fdd14cc16752fdca2))

### Tests

- **cli**: Repoint integration tests to current API; drop removed-feature tests ([4ed6cf1](https://github.com/gitehr/gitehr/commit/4ed6cf1f6b0de79f758298e8843294641547f044))

## [0.1.8] - 2026-06-01

### Bug fixes

- Update URL for opening docs in browser to match new port ([e1c0d4f](https://github.com/gitehr/gitehr/commit/e1c0d4f30d64790643e70d5588d624c814d9da5c))

- Update template path and journal tests for workspace structure ([c1c24b7](https://github.com/gitehr/gitehr/commit/c1c24b765786bbefa40961d0b9142c0079e36f5d))

### CI

- Replace MkDocs deploy workflow with Docusaurus ([4d63be0](https://github.com/gitehr/gitehr/commit/4d63be06f3eeea9016a8135563866495a6d21fc5))

### CI / dependencies

- **deps**: Bump clap from 4.5.60 to 4.6.1 ([6d7bb8c](https://github.com/gitehr/gitehr/commit/6d7bb8c08f55459dfc971e84417082d03258d43b))

- **deps**: Bump tracing-subscriber from 0.3.22 to 0.3.23 ([ec9c201](https://github.com/gitehr/gitehr/commit/ec9c20170ef260ffdfc59733a7cec9d43fec06fc))

- **deps**: Bump which from 8.0.0 to 8.0.2 ([be35707](https://github.com/gitehr/gitehr/commit/be35707d3978c4f8f8513e18edaecd319ae5a5bb))

- **deps**: Bump serial_test from 3.3.1 to 3.4.0 ([eda3c03](https://github.com/gitehr/gitehr/commit/eda3c03c4e9ac3d625f0445501f96c0428f112f0))

- **deps**: Bump futures from 0.3.31 to 0.3.32 ([823fbc0](https://github.com/gitehr/gitehr/commit/823fbc088d6b592c7cf055224fe8df583e4d2517))

- **deps**: Bump actions/upload-pages-artifact from 4 to 5 ([813b3f8](https://github.com/gitehr/gitehr/commit/813b3f89d2d2c56d9e7bd9384ddd88ccc06b448b))

- **deps**: Bump actions/configure-pages from 5 to 6 ([eeb71c7](https://github.com/gitehr/gitehr/commit/eeb71c7c0b5682ee12ba464ed0b9edf226b3dddc))

- **deps**: Bump actions/deploy-pages from 4 to 5 ([53545b3](https://github.com/gitehr/gitehr/commit/53545b3d58cb420dcd268fb46068f318db03ca82))

### Chores

- Update docker-compose.yml to change port mapping for docs service ([067a86e](https://github.com/gitehr/gitehr/commit/067a86ebf6f33744177a84ef062df14c83ac9f41))

- Add .marcus/ to gitignore for personal notes ([17b7ca4](https://github.com/gitehr/gitehr/commit/17b7ca4e9606ae1c1a4b3cb3b7e13881315613cc))

### Documentation

- Add FSH and Archie integration strategies to specs ([3a72bd4](https://github.com/gitehr/gitehr/commit/3a72bd41632af05eb8546b8808fb0a691bcaa91c))

- Add comprehensive MCP implementation summary ([ee0c4d3](https://github.com/gitehr/gitehr/commit/ee0c4d374b13493e88ed51517e0e427242cb622e))

- Add MCP usage guide and test script ([2d0c4f3](https://github.com/gitehr/gitehr/commit/2d0c4f3a7c7c03f8ad38ccad860d14cd5ce0af2b))

### Features

- Remove obsolete documentation files and update roadmap and spec for plugin system ([1f1afe8](https://github.com/gitehr/gitehr/commit/1f1afe8548270bdbb91093bda4e95262767abb52))

- Migrate docs site from MkDocs to Docusaurus 3.9.2 ([c5ee2ef](https://github.com/gitehr/gitehr/commit/c5ee2ef1218de2d36a9f2b80e06d7166f01c57eb))

- Add patient management commands to store module ([0f4c270](https://github.com/gitehr/gitehr/commit/0f4c27076c4333577b38010e4d78778f9d4d7711))

- Implement content-addressed storage and timestamp-prefixed UUIDs ([9ecead5](https://github.com/gitehr/gitehr/commit/9ecead56e75f1804ddc4b2d700a1c221a91ae230))

- Integrate Tauri MCP Bridge plugin for GUI development ([c6cd420](https://github.com/gitehr/gitehr/commit/c6cd420b66a8a98153afea7004494ba46ab187c7))

- Implement store root creation for multi-patient repositories ([5d299cf](https://github.com/gitehr/gitehr/commit/5d299cfd9c88c969a4d15a982e92c2b70743a77a))

- Implement MCP server and convert to workspace ([82b2ccf](https://github.com/gitehr/gitehr/commit/82b2ccf6ff8997e6aa60098a9a261774babf243b))

- Add script to update Rust and Node dependencies ([14adb51](https://github.com/gitehr/gitehr/commit/14adb517830e8d4be53d5472c3313d16def14550))

- Add agent and copilot instructions, update agents documentation for CLI commands ([a2f4ad0](https://github.com/gitehr/gitehr/commit/a2f4ad0cc8aad7ab35f846cd6da49c76d28f650e))

- Add .sisyphus/ to .gitignore ([85239e9](https://github.com/gitehr/gitehr/commit/85239e9bac4f32b02096c091e07b4803f2bf38a7))

## [0.1.7] - 2026-01-23

### Bug fixes

- Update .gitignore to ignore all .env files ([efc50e8](https://github.com/gitehr/gitehr/commit/efc50e8777ab253a813164695708cd99d91bc920))

### Chores

- Update dependencies and refactor YAML handling in journal commands ([ed31903](https://github.com/gitehr/gitehr/commit/ed319038b8a916be22127148e2d17e90d3496d95))

### Features

- Enhance App layout with transparent background and updated header/navbar/aside offsets ([f46bf24](https://github.com/gitehr/gitehr/commit/f46bf24527f2a116777c5bb459de3d6ece86ca3c))

- Add initial GitEHR roadmap outlining core CLI features, unimplemented commands, and documentation alignment ([aaece56](https://github.com/gitehr/gitehr/commit/aaece56409809ff73b5879849ec57ef120cd769f))

- Update command documentation and add placeholders for unimplemented features ([b040957](https://github.com/gitehr/gitehr/commit/b0409571deaa0437664782398cf8d328e1e88d0c))

- Add initial Copilot instructions and GitEHR agents documentation ([c30c32e](https://github.com/gitehr/gitehr/commit/c30c32e0939a101aca0d8dcbefb9d062e20d9dde))

## [0.1.6] - 2026-01-23

### Chores

- Update dependencies and remove unused packages in Cargo.lock ([892ceb3](https://github.com/gitehr/gitehr/commit/892ceb37bc2c45e592fc89943a0efc37a6405b3c))

### Features

- Add script to regenerate application icons from SVG source, and update all icons everywhere ([3e06ad9](https://github.com/gitehr/gitehr/commit/3e06ad95a57b6e5d36ec0fe1f440569523f1bb6a))

- Enhance documentation with glossary and improve links in the narrative ([52f16fc](https://github.com/gitehr/gitehr/commit/52f16fc4c1c3ac7f978280cba0207c8a3a552465))

- Update Tauri configuration and add application icon support ([ed52898](https://github.com/gitehr/gitehr/commit/ed52898fa2d5978c255e554c83b77707fcf6544a))

- Update dependencies and enhance UI with Mantine components ([fd1007c](https://github.com/gitehr/gitehr/commit/fd1007c12c26b02f1ce423af02f3fa2982d9f29d))

- Add command documentation for contributor, decrypt, encrypt, state, status, and transport ([96c6b24](https://github.com/gitehr/gitehr/commit/96c6b24612f9fd8f346f50afe59a848611c3fe54))

- Add dependabot configuration for automated dependency updates ([53d41fe](https://github.com/gitehr/gitehr/commit/53d41fed57b2b55dfe8b4ea2136fd28362ea3e88))

- Enhance script functionality and add version bumping script ([2091335](https://github.com/gitehr/gitehr/commit/209133579b66088a74bb755457c163d4ecc24965))

- Initialize Tauri + React application with Vite ([87c3cde](https://github.com/gitehr/gitehr/commit/87c3cde252f11e6a148a3802bbc9c52c4b467636))

## [0.1.5] - 2026-01-23


