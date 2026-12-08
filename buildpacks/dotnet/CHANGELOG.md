# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [1.3.1] - 2026-12-08

### Changed

- Updated libcnb to 0.32.2, which fixes events emitted by `on_error` being dropped from traces. ([#500](https://github.com/heroku/buildpacks-dotnet/pull/500))

### Added

- Support for .NET SDK versions: 10.0.116, 10.0.405, 11.0.101.

## [1.3.0] - 2026-11-11

### Changed

- File-based apps without an explicit target framework now default to .NET 11. ([#495](https://github.com/heroku/buildpacks-dotnet/pull/495))

## [1.2.0] - 2026-11-10

### Changed

- Builds using .NET 8 or .NET 9 now display an end-of-support warning. ([#494](https://github.com/heroku/buildpacks-dotnet/pull/494))

### Added

- Support for .NET SDK versions: 8.0.134, 8.0.428, 9.0.124, 9.0.321, 10.0.115, 10.0.404, 11.0.100.

## [1.1.1] - 2026-10-25

### Added

- Support for .NET SDK versions: 8.0.133, 8.0.427, 9.0.123, 9.0.320, 10.0.114, 10.0.403.

## [1.1.0] - 2026-10-15

### Fixed

- On Heroku-22, provide a private default `XDG_RUNTIME_DIR` for launch processes so .NET can initialize named mutexes when the stack's symlinked `HOME` is rejected. ([#482](https://github.com/heroku/buildpacks-dotnet/pull/482))

### Changed

- Updated libcnb to 0.32.0, which improves tarball decompression performance by switching to the `zlib-rs` backend, and includes OpenTelemetry crate upgrades. ([#479](https://github.com/heroku/buildpacks-dotnet/pull/479))

### Added

- Support for .NET SDK versions: 8.0.132, 8.0.426, 9.0.122, 9.0.319, 10.0.113, 10.0.402.

## [1.0.16] - 2026-09-09

### Added

- Support for .NET SDK versions: 8.0.131, 8.0.425, 9.0.121, 9.0.318, 10.0.112, 10.0.401.

## [1.0.15] - 2026-08-12

### Added

- Support for .NET SDK versions: 8.0.130, 8.0.424, 9.0.120, 9.0.317, 10.0.111, 10.0.303, 10.0.400.

## [1.0.14] - 2026-07-15

### Added

- Support for .NET SDK versions: 8.0.129, 8.0.423, 9.0.119, 9.0.316, 10.0.110, 10.0.302.

## [1.0.13] - 2026-07-08

### Changed

- Updated libcnb to 0.31.0, which includes OpenTelemetry crate upgrades. ([#450](https://github.com/heroku/buildpacks-dotnet/pull/450))

## [1.0.12] - 2026-06-09

### Added

- Support for .NET SDK versions: 8.0.128, 8.0.422, 9.0.118, 9.0.315, 10.0.109, 10.0.301.

## [1.0.11] - 2026-05-22

## [1.0.10] - 2026-05-21

## [1.0.9] - 2026-05-18

### Changed

- The "Unsupported target framework" error message now lists the actual supported TFMs (`net8.0`, `net9.0`, `net10.0`) instead of stale values. ([#431](https://github.com/heroku/buildpacks-dotnet/pull/431))

## [1.0.8] - 2026-05-13

### Added

- Support for .NET SDK versions: 8.0.127, 8.0.421, 9.0.117, 9.0.314, 10.0.108, 10.0.204, 10.0.300.

## [1.0.7] - 2026-04-21

### Fixed

- Transient HTTP errors (e.g. connection failures, timeouts, 5xx responses) when downloading the .NET SDK now retry, matching the existing behaviour for I/O errors. ([#415](https://github.com/heroku/buildpacks-dotnet/pull/415))

### Added

- Support for .NET SDK versions: 10.0.107, 10.0.203.

## [1.0.6] - 2026-04-14

### Added

- Support for .NET SDK versions: 8.0.126, 8.0.420, 9.0.116, 9.0.313, 10.0.106, 10.0.202.

## [1.0.5] - 2026-03-13

### Added

- Support for .NET SDK versions: 10.0.105, 10.0.201.

## [1.0.4] - 2026-03-10

### Added

- Support for .NET SDK versions: 8.0.125, 8.0.419, 9.0.115, 9.0.312, 10.0.104, 10.0.200.

## [1.0.3] - 2026-02-10

### Added

- Support for .NET SDK versions: 8.0.124, 8.0.418, 9.0.114, 9.0.311, 10.0.103.

## [1.0.2] - 2026-01-21

### Added

- Support for .NET SDK versions: 9.0.310.

## [1.0.1] - 2026-01-15

### Fixed

- The .NET SDK inventory was updated with correct checksum values for version 9.0.113 release artifacts. ([#375](https://github.com/heroku/buildpacks-dotnet/pull/375))

## [1.0.0] - 2026-01-13

### Added

- Support for .NET SDK versions: 8.0.123, 8.0.417, 9.0.113, 9.0.309, 10.0.102.

## [0.15.0] - 2026-01-08

### Fixed

- Launch process detection now skips projects whose executables don't exist at the expected path. ([#364](https://github.com/heroku/buildpacks-dotnet/pull/364))

## [0.14.0] - 2025-12-13

### Added

- Support for configuring the target framework using `Directory.Build.props`. ([#362](https://github.com/heroku/buildpacks-dotnet/pull/362))
- Support for configuring the `AssemblyName` property in file-based apps. ([#359](https://github.com/heroku/buildpacks-dotnet/pull/359))

### Fixed

- Fixed an issue where leading whitespace in file-based app configuration values was incorrectly included. ([#359](https://github.com/heroku/buildpacks-dotnet/pull/359))

## [0.13.0] - 2025-12-09

### Changed

- Improved `global.json` parsing to validate `rollForward` policy values and provide clearer error messages for invalid SDK versions. ([#357](https://github.com/heroku/buildpacks-dotnet/pull/357))

### Added

- Support for .NET SDK versions: 10.0.101.

## [0.12.0] - 2025-12-04

### Changed

- Improved error handling when configured solution file doesn't exist, has an invalid extension, or is not a simple filename. ([#340](https://github.com/heroku/buildpacks-dotnet/pull/340))
- The buildpack now configures the `web` process type as the default launch process when only a single web application is detected. ([#350](https://github.com/heroku/buildpacks-dotnet/pull/350))

### Fixed

- `global.json` SDK version matching now correctly respects .NET SDK feature band boundaries when using `patch` or `latestPatch` roll-forward policies. ([#348](https://github.com/heroku/buildpacks-dotnet/pull/348))
- The default `global.json` roll-forward policy now defaults to `patch`. ([#348](https://github.com/heroku/buildpacks-dotnet/pull/348))

## [0.11.2] - 2025-11-20

### Added

- Support for .NET SDK versions: 9.0.308.

## [0.11.1] - 2025-11-11

### Added

- Support for .NET SDK versions: 8.0.122, 8.0.319, 8.0.416, 9.0.112, 9.0.307, 10.0.100.

## [0.11.0] - 2025-11-11

### Added

- Support for .NET 10 file-based apps. ([#336](https://github.com/heroku/buildpacks-dotnet/pull/336))

### Changed

- Refactored .NET project file parsing to allign with MSBuild behavior and project file semantics. ([#335](https://github.com/heroku/buildpacks-dotnet/pull/335))

## [0.10.0] - 2025-10-21

### Added

- Support for the SLNX (`.slnx`) solution file format. ([#329](https://github.com/heroku/buildpacks-dotnet/pull/329))

## [0.9.2] - 2025-10-14

### Added

- Support for .NET SDK versions: 8.0.121, 8.0.318, 8.0.415, 9.0.111, 9.0.306, 10.0.100-rc.2.25502.107.

## [0.9.1] - 2025-10-03

### Changed

- Enhanced dotnet command failure error messages with clearer guidance and NuGet status link for troubleshooting. ([#323](https://github.com/heroku/buildpacks-dotnet/pull/323))

## [0.9.0] - 2025-09-12

### Changed

- The buildpack now only passes detection when solution or project files are present in the root directory. ([#320](https://github.com/heroku/buildpacks-dotnet/pull/320))

### Added

- Support for configuring the solution file to build and publish via `SOLUTION_FILE` environment variable. ([#319](https://github.com/heroku/buildpacks-dotnet/pull/319))

## [0.8.1] - 2025-09-09

### Added

- Support for .NET SDK versions: 8.0.120, 8.0.317, 8.0.414, 9.0.110, 9.0.305, 10.0.100-rc.1.25451.107.

## [0.8.0] - 2025-09-08

### Changed

- The buildpack now requires an explicitly configured solution file when multiple solutions are present in the root directory. ([#312](https://github.com/heroku/buildpacks-dotnet/pull/312))
- Enhanced detection failure error message with actionable guidance and link to relevant documentation. ([#314](https://github.com/heroku/buildpacks-dotnet/pull/314))

### Added

- Support for configuring the solution to build and publish in `project.toml`, including solutions located in subdirectories. ([#310](https://github.com/heroku/buildpacks-dotnet/pull/310), [#313](https://github.com/heroku/buildpacks-dotnet/pull/313), [#314](https://github.com/heroku/buildpacks-dotnet/pull/314))

## [0.7.0] - 2025-08-27

### Added

- Support for customizing the default build configuration and MSBuild verbosity level with a `project.toml` file. ([#303](https://github.com/heroku/buildpacks-dotnet/pull/303))

### Changed

- The buildpack now supports projects using .NET 10.0 preview releases (without custom `global.json` config). ([#301](https://github.com/heroku/buildpacks-dotnet/pull/301))

## [0.6.1] - 2025-08-14

### Added

- Support for .NET SDK versions: 10.0.100-preview.1.25120.13, 10.0.100-preview.2.25164.34, 10.0.100-preview.3.25201.16, 10.0.100-preview.4.25258.110, 10.0.100-preview.5.25277.114, 10.0.100-preview.6.25358.103, 10.0.100-preview.7.25380.108.

## [0.6.0] - 2025-08-05

### Added

- Support for .NET SDK versions: 8.0.119, 8.0.316, 8.0.413, 9.0.109, 9.0.304.

## [0.5.8] - 2025-07-18

### Added

- Support for .NET SDK versions: 9.0.303.

## [0.5.7] - 2025-07-08

### Added

- Support for .NET SDK versions: 8.0.118, 8.0.315, 8.0.412, 9.0.108, 9.0.302.

## [0.5.6] - 2025-07-05

### Added

- Instrumentation of .NET SDK resolution and download operations. ([#278](https://github.com/heroku/buildpacks-dotnet/pull/278))

## [0.5.5] - 2025-06-24

### Removed

- A warning about breaking launch process type name changes (introduced in version [0.5.0](#050---2025-04-14)) is no longer written to the buildpack log output. ([#275](https://github.com/heroku/buildpacks-dotnet/pull/275))

## [0.5.4] - 2025-06-12

### Added

- Support for .NET SDK versions: 8.0.117, 8.0.314, 8.0.411, 9.0.107, 9.0.205, 9.0.301.

## [0.5.3] - 2025-05-26

### Added

- Support for .NET SDK versions: 8.0.313, 8.0.410.

## [0.5.2] - 2025-05-13

### Added

- Support for .NET SDK versions: 8.0.116, 8.0.312, 8.0.409, 9.0.106, 9.0.204, 9.0.300.

## [0.5.1] - 2025-05-09

### Changed

- Enhance error message for missing project references in solution files to include common causes and detailed resolution steps. ([#259](https://github.com/heroku/buildpacks-dotnet/pull/259))
- The .NET SDK inventory was updated with new release artifact download URLs. ([#263](https://github.com/heroku/buildpacks-dotnet/pull/263))

## [0.5.0] - 2025-04-14

### Changed

- The buildpack now lowercases launch process type names, and replaces spaces, dots (`.`), and underscores (`_`) with hyphens (`-`) for broader compatibility. ([#252](https://github.com/heroku/buildpacks-dotnet/pull/252))

## [0.4.1] - 2025-04-09

### Added

- Support for .NET SDK versions: 8.0.115, 8.0.311, 8.0.408, 9.0.105, 9.0.203.

## [0.4.0] - 2025-03-25

### Changed

- The buildpack will now set the process type `web` for a single web application within a solution. When a solution contains multiple web applications, the process type is derived from the project assembly name. ([#242](https://github.com/heroku/buildpacks-dotnet/pull/242))

## [0.3.6] - 2025-03-20

### Changed

- The buildpack now sanitizes launch process type names, based on project assembly names, by filtering out invalid characters. ([#237](https://github.com/heroku/buildpacks-dotnet/pull/237))
- Launch process commands with paths containing special characters (including spaces) are now properly quoted. ([#239](https://github.com/heroku/buildpacks-dotnet/pull/239))
- The `test` launch process, added when targeting the test execution environment, now properly handles solution/project filenames containing special characters (including spaces). ([#240](https://github.com/heroku/buildpacks-dotnet/pull/240))

## [0.3.5] - 2025-03-19

### Added

- Support for .NET SDK versions: 9.0.202.

## [0.3.4] - 2025-03-17

### Changed

- The buildpack will now restore .NET tools for any execution environment. ([#226](https://github.com/heroku/buildpacks-dotnet/pull/226))
- Restored .NET tools are now available for later buildpacks. ([#226](https://github.com/heroku/buildpacks-dotnet/pull/226))
- The log output now reflects whether a project or solution file was used for SDK version detection. ([#224](https://github.com/heroku/buildpacks-dotnet/pull/224))

## [0.3.3] - 2025-03-13

### Added

- Support for `test` and `production` execution environments. ([#222](https://github.com/heroku/buildpacks-dotnet/pull/222))

### Changed

- The NuGet cache layer is now a build layer and available for later buildpacks. ([#221](https://github.com/heroku/buildpacks-dotnet/pull/221))

## [0.3.2] - 2025-03-11

### Added

- Support for .NET SDK versions: 8.0.114, 8.0.310, 8.0.407, 9.0.104, 9.0.201.

## [0.3.1] - 2025-03-10

### Changed

- The .NET SDK inventory was updated with new download URLs for version 9.0 release artifacts. ([#203](https://github.com/heroku/buildpacks-dotnet/pull/203))
- The buildpack will now skip NuGet package XML doc extraction when running `dotnet publish`. ([#212](https://github.com/heroku/buildpacks-dotnet/pull/212))
- The build configuration is no longer written to the log before the `dotnet publish` command (which still includes the build configuration value when specified). ([#213](https://github.com/heroku/buildpacks-dotnet/pull/213))

## [0.3.0] - 2025-02-28

### Changed

- The `sdk` element in detected `global.json` files is no longer required. The SDK version to install is now inferred from the solution/project files when `global.json` doesn't define SDK configuration. ([#202](https://github.com/heroku/buildpacks-dotnet/pull/202))
- The buildpack will now set `--artifacts-path` to a temporary directory during `dotnet publish`. This change reduces the number of unused, duplicated and/or intermediate files in the app directory. Published output for each project is still written to the same location relative to the the project directory (`bin/publish`, as configured using the `PublishDir` property). ([#186](https://github.com/heroku/buildpacks-dotnet/pull/186))

## [0.2.2] - 2025-02-12

### Added

- The buildpack will now restore .NET tools when a tool manifest file is detected. ([#194](https://github.com/heroku/buildpacks-dotnet/pull/194))

## [0.2.1] - 2025-02-12

### Changed

- The .NET SDK inventory was updated with new download URLs for version 9.0 release artifacts. ([#197](https://github.com/heroku/buildpacks-dotnet/pull/197))

### Added

- Support for .NET SDK versions: 8.0.113, 8.0.309, 8.0.406, 9.0.103, 9.0.200. ([#197](https://github.com/heroku/buildpacks-dotnet/pull/197))

## [0.2.0] - 2025-02-10

### Changed

- Detected process types are now only registered as launch processes when no Procfile is present. ([#185](https://github.com/heroku/buildpacks-dotnet/pull/185))
- The .NET SDK inventory was updated with new download URLs for version 9.0 release artifacts. ([#193](https://github.com/heroku/buildpacks-dotnet/pull/193))

### Added

- Enabled `libcnb`'s `trace` feature. ([#184](https://github.com/heroku/buildpacks-dotnet/pull/184))

## [0.1.10] - 2025-01-15

### Changed

- Error messages are now printed to stderr. ([#173](https://github.com/heroku/buildpacks-dotnet/pull/173))

### Added

- Support for .NET SDK versions: 8.0.112, 8.0.308, 8.0.405, 9.0.102.

## [0.1.9] - 2024-12-04

### Added

- Support for .NET SDK versions: 9.0.101.

## [0.1.8] - 2024-11-30

### Changed

- The buildpack will now retry SDK downloads up to 5 times ([#160](https://github.com/heroku/buildpacks-dotnet/pull/160))

## [0.1.7] - 2024-11-26

### Changed

- Web application launch processes now configure Kestrel to bind both IPv4 and IPv6 addresses. ([#156](https://github.com/heroku/buildpacks-dotnet/pull/156))

## [0.1.6] - 2024-11-12

### Added

- Support for .NET SDK versions: 8.0.111, 8.0.307, 8.0.404, 9.0.100.

## [0.1.5] - 2024-11-11

### Changed

- The buildpack will now retry SDK downloads when the request failure is caused by I/O errors. ([#140](https://github.com/heroku/buildpacks-dotnet/pull/140))

### Added

- Support for .NET SDK versions: 9.0.100-preview.1.24101.2, 9.0.100-preview.2.24157.14, 9.0.100-preview.3.24204.13, 9.0.100-preview.4.24267.66, 9.0.100-preview.5.24307.3, 9.0.100-preview.6.24328.19, 9.0.100-preview.7.24407.12, 9.0.100-rc.1.24452.12, 9.0.100-rc.2.24474.11.

## [0.1.4] - 2024-10-09

### Added

- Support for .NET SDK versions: 8.0.110, 8.0.306, 8.0.403.

## [0.1.3] - 2024-09-25

### Added

- Support for .NET SDK versions: 8.0.402.

## [0.1.2] - 2024-08-29

### Changed

- Enhanced buildpack log output to provide more detailed information on launch process detection and registration. ([#124](https://github.com/heroku/buildpacks-dotnet/pull/124))
- Set the `PublishDir` MSBuild property to `bin/publish` when running `dotnet publish`. This change ensures that the publish output for each project is consistently placed in the same directory relative to the project file, making it easier to write `Procfile` commands that work across different OS/architectures (e.g. `linux-arm64`, `linux-x64` RIDs), build configurations (e.g. `Release`, `Debug`), and Target Framework Monikers (e.g. `net8.0`, `net6.0`). ([#121](https://github.com/heroku/buildpacks-dotnet/pull/121))

## [0.1.1] - 2024-08-19

### Added

- Support for .NET SDK versions: 8.0.401.

## [0.1.0] - 2024-08-15

### Added

- Initial implementation.

[unreleased]: https://github.com/heroku/buildpacks-dotnet/compare/v1.3.1...HEAD
[1.3.1]: https://github.com/heroku/buildpacks-dotnet/compare/v1.3.0...v1.3.1
[1.3.0]: https://github.com/heroku/buildpacks-dotnet/compare/v1.2.0...v1.3.0
[1.2.0]: https://github.com/heroku/buildpacks-dotnet/compare/v1.1.1...v1.2.0
[1.1.1]: https://github.com/heroku/buildpacks-dotnet/compare/v1.1.0...v1.1.1
[1.1.0]: https://github.com/heroku/buildpacks-dotnet/compare/v1.0.16...v1.1.0
[1.0.16]: https://github.com/heroku/buildpacks-dotnet/compare/v1.0.15...v1.0.16
[1.0.15]: https://github.com/heroku/buildpacks-dotnet/compare/v1.0.14...v1.0.15
[1.0.14]: https://github.com/heroku/buildpacks-dotnet/compare/v1.0.13...v1.0.14
[1.0.13]: https://github.com/heroku/buildpacks-dotnet/compare/v1.0.12...v1.0.13
[1.0.12]: https://github.com/heroku/buildpacks-dotnet/compare/v1.0.11...v1.0.12
[1.0.11]: https://github.com/heroku/buildpacks-dotnet/compare/v1.0.10...v1.0.11
[1.0.10]: https://github.com/heroku/buildpacks-dotnet/compare/v1.0.9...v1.0.10
[1.0.9]: https://github.com/heroku/buildpacks-dotnet/compare/v1.0.8...v1.0.9
[1.0.8]: https://github.com/heroku/buildpacks-dotnet/compare/v1.0.7...v1.0.8
[1.0.7]: https://github.com/heroku/buildpacks-dotnet/compare/v1.0.6...v1.0.7
[1.0.6]: https://github.com/heroku/buildpacks-dotnet/compare/v1.0.5...v1.0.6
[1.0.5]: https://github.com/heroku/buildpacks-dotnet/compare/v1.0.4...v1.0.5
[1.0.4]: https://github.com/heroku/buildpacks-dotnet/compare/v1.0.3...v1.0.4
[1.0.3]: https://github.com/heroku/buildpacks-dotnet/compare/v1.0.2...v1.0.3
[1.0.2]: https://github.com/heroku/buildpacks-dotnet/compare/v1.0.1...v1.0.2
[1.0.1]: https://github.com/heroku/buildpacks-dotnet/compare/v1.0.0...v1.0.1
[1.0.0]: https://github.com/heroku/buildpacks-dotnet/compare/v0.15.0...v1.0.0
[0.15.0]: https://github.com/heroku/buildpacks-dotnet/compare/v0.14.0...v0.15.0
[0.14.0]: https://github.com/heroku/buildpacks-dotnet/compare/v0.13.0...v0.14.0
[0.13.0]: https://github.com/heroku/buildpacks-dotnet/compare/v0.12.0...v0.13.0
[0.12.0]: https://github.com/heroku/buildpacks-dotnet/compare/v0.11.2...v0.12.0
[0.11.2]: https://github.com/heroku/buildpacks-dotnet/compare/v0.11.1...v0.11.2
[0.11.1]: https://github.com/heroku/buildpacks-dotnet/compare/v0.11.0...v0.11.1
[0.11.0]: https://github.com/heroku/buildpacks-dotnet/compare/v0.10.0...v0.11.0
[0.10.0]: https://github.com/heroku/buildpacks-dotnet/compare/v0.9.2...v0.10.0
[0.9.2]: https://github.com/heroku/buildpacks-dotnet/compare/v0.9.1...v0.9.2
[0.9.1]: https://github.com/heroku/buildpacks-dotnet/compare/v0.9.0...v0.9.1
[0.9.0]: https://github.com/heroku/buildpacks-dotnet/compare/v0.8.1...v0.9.0
[0.8.1]: https://github.com/heroku/buildpacks-dotnet/compare/v0.8.0...v0.8.1
[0.8.0]: https://github.com/heroku/buildpacks-dotnet/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/heroku/buildpacks-dotnet/compare/v0.6.1...v0.7.0
[0.6.1]: https://github.com/heroku/buildpacks-dotnet/compare/v0.6.0...v0.6.1
[0.6.0]: https://github.com/heroku/buildpacks-dotnet/compare/v0.5.8...v0.6.0
[0.5.8]: https://github.com/heroku/buildpacks-dotnet/compare/v0.5.7...v0.5.8
[0.5.7]: https://github.com/heroku/buildpacks-dotnet/compare/v0.5.6...v0.5.7
[0.5.6]: https://github.com/heroku/buildpacks-dotnet/compare/v0.5.5...v0.5.6
[0.5.5]: https://github.com/heroku/buildpacks-dotnet/compare/v0.5.4...v0.5.5
[0.5.4]: https://github.com/heroku/buildpacks-dotnet/compare/v0.5.3...v0.5.4
[0.5.3]: https://github.com/heroku/buildpacks-dotnet/compare/v0.5.2...v0.5.3
[0.5.2]: https://github.com/heroku/buildpacks-dotnet/compare/v0.5.1...v0.5.2
[0.5.1]: https://github.com/heroku/buildpacks-dotnet/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/heroku/buildpacks-dotnet/compare/v0.4.1...v0.5.0
[0.4.1]: https://github.com/heroku/buildpacks-dotnet/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/heroku/buildpacks-dotnet/compare/v0.3.6...v0.4.0
[0.3.6]: https://github.com/heroku/buildpacks-dotnet/compare/v0.3.5...v0.3.6
[0.3.5]: https://github.com/heroku/buildpacks-dotnet/compare/v0.3.4...v0.3.5
[0.3.4]: https://github.com/heroku/buildpacks-dotnet/compare/v0.3.3...v0.3.4
[0.3.3]: https://github.com/heroku/buildpacks-dotnet/compare/v0.3.2...v0.3.3
[0.3.2]: https://github.com/heroku/buildpacks-dotnet/compare/v0.3.1...v0.3.2
[0.3.1]: https://github.com/heroku/buildpacks-dotnet/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/heroku/buildpacks-dotnet/compare/v0.2.2...v0.3.0
[0.2.2]: https://github.com/heroku/buildpacks-dotnet/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/heroku/buildpacks-dotnet/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/heroku/buildpacks-dotnet/compare/v0.1.10...v0.2.0
[0.1.10]: https://github.com/heroku/buildpacks-dotnet/compare/v0.1.9...v0.1.10
[0.1.9]: https://github.com/heroku/buildpacks-dotnet/compare/v0.1.8...v0.1.9
[0.1.8]: https://github.com/heroku/buildpacks-dotnet/compare/v0.1.7...v0.1.8
[0.1.7]: https://github.com/heroku/buildpacks-dotnet/compare/v0.1.6...v0.1.7
[0.1.6]: https://github.com/heroku/buildpacks-dotnet/compare/v0.1.5...v0.1.6
[0.1.5]: https://github.com/heroku/buildpacks-dotnet/compare/v0.1.4...v0.1.5
[0.1.4]: https://github.com/heroku/buildpacks-dotnet/compare/v0.1.3...v0.1.4
[0.1.3]: https://github.com/heroku/buildpacks-dotnet/compare/v0.1.2...v0.1.3
[0.1.2]: https://github.com/heroku/buildpacks-dotnet/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/heroku/buildpacks-dotnet/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/heroku/buildpacks-dotnet/releases/tag/v0.1.0
