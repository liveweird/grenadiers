#!/usr/bin/env python3
import hashlib
import importlib.util
import json
import os
import shutil
import subprocess
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("local_server_parallel", HERE / "local-server-parallel.py")
module = importlib.util.module_from_spec(spec); spec.loader.exec_module(module)

wrapper_spec = importlib.util.spec_from_file_location("native_cpu_tests", HERE / "native-cpu-tests.py")
wrapper = importlib.util.module_from_spec(wrapper_spec); wrapper_spec.loader.exec_module(wrapper)


class WrapperRunner:
    def __init__(self): self.calls = []
    def select_binary(self, release):
        self.calls.append(("select", release))
        return Path("release-server" if release else "debug-server")
    def execute_ordinary_and_isolated(self, profile, binary, *, release):
        self.calls.append(("execute", profile, binary, release))


debug_wrapper = WrapperRunner(); wrapper.main([], debug_wrapper)
assert debug_wrapper.calls == [
    ("select", False), ("execute", "debug", Path("debug-server"), False)]
release_wrapper = WrapperRunner(); wrapper.main(["--release"], release_wrapper)
assert release_wrapper.calls == [
    ("select", True), ("execute", "release", Path("release-server"), True)]
invalid_wrapper = WrapperRunner()
try:
    wrapper.main(["--unknown"], invalid_wrapper)
except SystemExit as error:
    assert error.code == 2
else:
    raise AssertionError("unknown native CPU runner argument accepted")
assert invalid_wrapper.calls == []


with tempfile.TemporaryDirectory(prefix="grenadiers-cargo-json-stream-") as temporary:
    binary = Path(temporary) / "server-libtest"
    binary.write_text("fixture executable")
    cargo_message = json.dumps({"reason": "compiler-artifact",
        "target": {"name": "grenadiers_server", "kind": ["lib"]},
        "profile": {"test": True}, "executable": str(binary)}) + "\n"
    original_run = module.run
    original_isolated = module.ISOLATED_TESTS

    def fake_run(command, **kwargs):
        if command[0] == "cargo":
            assert kwargs.get("capture") is True and kwargs.get("merge_stderr") is False
            return subprocess.CompletedProcess(command, 0, stdout=cargo_message)
        if command[0] == str(binary.resolve()):
            return subprocess.CompletedProcess(command, 0, stdout=
                f"{module.HEAVY_TEST}: test\n"
                + "".join(f"{test}: test\n" for test in original_isolated)
                + f"{module.INSTRUMENTATION_PROBE_TEST}: test\n")
        raise AssertionError(f"unexpected command: {command}")

    module.run = fake_run
    try:
        assert module.select_binary(False) == binary.resolve()
        module.ISOLATED_TESTS = (*original_isolated[:-1], "missing::isolated")
        try:
            module.select_binary(False)
        except ValueError as error:
            assert "missing or duplicated" in str(error)
        else:
            raise AssertionError("missing isolated test accepted")
        module.ISOLATED_TESTS = original_isolated
    finally:
        module.ISOLATED_TESTS = original_isolated
        module.run = original_run

    inherited = {"CARGO_LLVM_COV": "1", "CARGO_LLVM_COV_TARGET_DIR": "/stale-target",
        "__CARGO_LLVM_COV_RUSTC_WRAPPER": "1", "LLVM_PROFILE_FILE": "/stale.profraw",
        "RUSTC_WRAPPER": "/tool/cargo-llvm-cov", "RUSTFLAGS": "-C debuginfo=1"}
    previous = {key: os.environ.get(key) for key in inherited}
    try:
        os.environ.update(inherited)
        base = module.coverage_base_environment(Path(temporary) / "isolated-coverage")
        assert not any(key in base for key in inherited if key != "RUSTFLAGS")
        assert base["RUSTFLAGS"] == inherited["RUSTFLAGS"]
        assert base["CARGO_TARGET_DIR"].endswith("/isolated-coverage")
    finally:
        for key, value in previous.items():
            if value is None: os.environ.pop(key, None)
            else: os.environ[key] = value

with tempfile.TemporaryDirectory(prefix="grenadiers-workspace-artifacts-") as temporary:
    root = Path(temporary)
    binaries = [root / name for name in ("core-libtest", "server-libtest", "server-main-test")]
    for binary in binaries:
        binary.write_text("fixture executable")
        binary.chmod(0o755)
    messages = []
    for index, binary in enumerate(binaries):
        messages.append(json.dumps({"reason": "compiler-artifact", "package_id": f"pkg-{index}",
            "target": {"name": binary.name, "kind": ["lib" if index < 2 else "bin"]},
            "profile": {"test": True}, "executable": str(binary)}))
    messages.append(json.dumps({"reason": "build-finished", "success": True}))
    original_run = module.run
    listed_commands = []

    def fake_workspace_run(command, **kwargs):
        if command[:3] == ["cargo", "test", "--workspace"]:
            return subprocess.CompletedProcess(command, 0, stdout="\n".join(messages) + "\n")
        listed_commands.append(command)
        if command[0] == str(binaries[1].resolve()):
            return subprocess.CompletedProcess(command, 0, stdout=
                f"{module.HEAVY_TEST}: test\n"
                + "".join(f"{test}: test\n" for test in module.ISOLATED_TESTS)
                + f"{module.INSTRUMENTATION_PROBE_TEST}: test\n")
        if command[0] in {str(binaries[0].resolve()), str(binaries[2].resolve())}:
            return subprocess.CompletedProcess(command, 0, stdout="unrelated: test\n")
        raise AssertionError(f"unexpected command: {command}")

    module.run = fake_workspace_run
    try:
        artifact_env = {"CARGO_LLVM_COV_TARGET_DIR": str(root.resolve())}
        artifacts, selected_binary = module.capture_workspace_executables(artifact_env)
        assert selected_binary == binaries[1].resolve() and len(artifacts) == 3
        assert {item["targetKind"][0] for item in artifacts} == {"lib", "bin"}
        empty_messages = messages
        messages = [json.dumps({"reason": "build-finished", "success": True})]
        try:
            module.capture_workspace_executables(artifact_env)
        except ValueError as error:
            assert "no test executables" in str(error)
        else:
            raise AssertionError("empty workspace executable selection accepted")
        messages = ["not-json"]
        try:
            module.capture_workspace_executables(artifact_env)
        except ValueError as error:
            assert "malformed" in str(error)
        else:
            raise AssertionError("malformed workspace executable selection accepted")
        messages = empty_messages
        leaf_symlink = root / "server-libtest-link"
        leaf_symlink.symlink_to(binaries[1])
        linked_messages = list(messages)
        linked_messages[1] = linked_messages[1].replace(str(binaries[1]), str(leaf_symlink))
        messages = linked_messages
        listed_before = len(listed_commands)
        try:
            module.capture_workspace_executables(artifact_env)
        except ValueError as error:
            assert "missing or unsafe" in str(error)
        else:
            raise AssertionError("leaf-symlink Cargo executable accepted")
        assert len(listed_commands) == listed_before
        messages = empty_messages
    finally:
        module.run = original_run

progress = "import sys; print('{\"reason\":\"build-finished\",\"success\":true}'); print('Finished test profile', file=sys.stderr)"
captured = module.run(["python3", "-c", progress], capture=True, merge_stderr=False)
assert json.loads(captured.stdout)["success"] is True and "Finished" not in captured.stdout

with tempfile.TemporaryDirectory(prefix="grenadiers-isolated-profile-") as temporary:
    root = Path(temporary)
    binary = root / "server-libtest"; binary.write_text("fixture")
    raw = root / "baseline"; raw.mkdir()
    profile_pattern = str(raw / "%p-%18m.profraw")
    profile_env = {"LLVM_PROFILE_FILE": profile_pattern, "PRESERVED": "yes"}
    calls = []
    original_run = module.run

    def fake_profile_run(command, **kwargs):
        calls.append((command, kwargs.get("env")))
        assert kwargs.get("env") is profile_env
        if command[0] == "cargo":
            assert command.count("--skip") == 1 + len(module.ISOLATED_TESTS)
            assert module.HEAVY_TEST in command
            assert all(test in command for test in module.ISOLATED_TESTS)
            (raw / "ordinary.profraw").write_bytes(b"ordinary")
        elif command[0] == str(binary):
            assert command == [str(binary), *module.ISOLATED_TESTS, "--exact", "--show-output",
                               "--test-threads=1"]
            (raw / "isolated.profraw").write_bytes(b"isolated")
        else:
            raise AssertionError(f"unexpected command: {command}")
        return subprocess.CompletedProcess(command, 0)

    module.run = fake_profile_run
    try:
        isolated = module.execute_ordinary_and_isolated(
            "coverage", binary, env=profile_env, raw_dir=raw)
        assert len(calls) == 2 and isolated["executionsPerTest"] == 1
        assert isolated["names"] == list(module.ISOLATED_TESTS)
        assert isolated["profile"] == "coverage"
        assert isolated["concurrentOrdinaryOrMaskWork"] is False
        assert isolated["rawProfileCount"] == 1
        assert profile_env == {"LLVM_PROFILE_FILE": profile_pattern, "PRESERVED": "yes"}
        assert {path.name for path in raw.glob("*.profraw")} == {
            "ordinary.profraw", "isolated.profraw"}
        inventory = module.raw_profile_inventory([raw])
        assert {Path(item["path"]).name for item in inventory[0]["files"]} == {
            "ordinary.profraw", "isolated.profraw"}
    finally:
        module.run = original_run


def plan(count):
    capacity = 8
    requested_total = count * capacity
    catalog = [1 << index for index in range(requested_total.bit_length() - 1)]
    total = 2 ** len(catalog); count = (total + capacity - 1) // capacity
    return module.validate_plan({"schemaVersion": 1, "source": "a" * 40, "catalog": catalog,
        "capacity": capacity, "totalCardinality": total, "partitionCount": count,
        "ranges": [{"index": index, "startOrdinal": index * capacity,
                    "endOrdinalExclusive": min((index + 1) * capacity, total)} for index in range(count)]},
        "a" * 40)


for count in (1, 4, 8):
    value = plan(count); buckets = module.schedule(value, 4)
    indexes = [item["index"] for bucket in buckets for item in bucket]
    assert sorted(indexes) == list(range(value["partitionCount"]))
    assert len(indexes) == len(set(indexes)) and all(buckets)

try:
    bad = plan(4); bad["ranges"][1]["startOrdinal"] += 1
    module.validate_plan(bad, "a" * 40)
except ValueError:
    pass
else:
    raise AssertionError("gapped range accepted")
try:
    bad = plan(4); bad["ranges"][1] = dict(bad["ranges"][0], index=1)
    module.validate_plan(bad, "a" * 40)
except ValueError:
    pass
else:
    raise AssertionError("duplicated range accepted")

single = plan(1); selected = single["ranges"][0]
zero = {"schemaVersion": 1, "source": single["source"], "profile": "debug",
        "selection": "partition", "partitionIndex": 0, "partitionCount": 1,
        "startOrdinal": selected["startOrdinal"], "endOrdinalExclusive": selected["endOrdinalExclusive"],
        "observedCount": 0, "totalCardinality": single["totalCardinality"]}
try:
    module.verify_summary(module.SUMMARY_PREFIX + __import__("json").dumps(zero), single, "debug", 0)
except ValueError:
    pass
else:
    raise AssertionError("zero-selected partition accepted")

executed = []
assert module.parallel_map([[{"index": 0}], [{"index": 1}]],
                           lambda slot, items: executed.append((slot, items[0]["index"]))) == [None, None]
assert sorted(executed) == [(0, 0), (1, 1)]
try:
    module.parallel_map([[{"index": 0}], [{"index": 1}]],
                        lambda slot, _items: (_ for _ in ()).throw(RuntimeError("child failed"))
                        if slot == 1 else slot)
except RuntimeError as error:
    assert str(error) == "child failed"
else:
    raise AssertionError("worker failure not propagated")


with tempfile.TemporaryDirectory(prefix="grenadiers-llvm-cov-discovery-") as temporary:
    fixture_root = Path(temporary)
    fixture = fixture_root / "current"
    stale_fixture = fixture_root / "stale"
    for workspace in (fixture, stale_fixture):
        (workspace / "src").mkdir(parents=True)
        (workspace / "Cargo.toml").write_text(
            '[package]\nname = "llvm-cov-discovery-fixture"\nversion = "0.0.0"\nedition = "2021"\n'
        )
    (fixture / "src/lib.rs").write_text(
        "pub fn covered() -> u8 { 1 }\n"
        "#[cfg(test)] mod test_support;\n"
        "#[cfg(test)] mod tests { use super::*;\n"
        "#[test] fn heavy() { assert_eq!(covered(), 1); }\n"
        "#[test] fn isolated_0() { assert_eq!(covered(), 1); }\n"
        "#[test] fn isolated_1() { assert_eq!(covered(), 1); }\n"
        "#[test] fn isolated_2() { assert_eq!(covered(), 1); }\n"
        "#[test] fn isolated_3() { assert_eq!(covered(), 1); }\n"
        "#[test] fn blank_database_url_disables_postgres() { "
        "assert_eq!(test_support::helper(), 7); } }\n"
    )
    (fixture / "src/main.rs").write_text(
        "fn value() -> u8 { 3 }\nfn main() { assert_eq!(value(), 3); }\n"
        "#[cfg(test)] mod tests { #[test] fn main_is_covered() { super::main(); } }\n"
    )
    (fixture / "src/test_support.rs").write_text("pub fn helper() -> u8 { 7 }\n")
    (fixture / "scripts").mkdir()
    (fixture / "scripts/coverage-exclusions.txt").write_text(
        "(^|/)([^/]*_)?test_support\\.rs$\n")
    (stale_fixture / "src/lib.rs").write_text(
        "\n".join(f"pub fn stale_{index}(value: bool) -> u8 {{ if value {{ 1 }} else {{ 0 }} }}"
                  for index in range(64)) + "\n"
    )
    with (stale_fixture / "Cargo.toml").open("a") as manifest_file:
        manifest_file.write("[features]\nstale = []\n")

    original_root = module.ROOT
    original_heavy = module.HEAVY_TEST
    original_isolated = module.ISOLATED_TESTS
    original_probe = module.INSTRUMENTATION_PROBE_TEST
    module.ROOT = fixture
    module.HEAVY_TEST = "tests::heavy"
    module.ISOLATED_TESTS = tuple(f"tests::isolated_{index}" for index in range(4))
    module.INSTRUMENTATION_PROBE_TEST = "tests::blank_database_url_disables_postgres"
    try:
        manifest = str(fixture / "Cargo.toml")
        ordinary_run = subprocess.run(
            ["cargo", "test", "--manifest-path", manifest, "--message-format=json"],
            check=True, cwd=fixture, capture_output=True, text=True,
        )
        ordinary = [
            Path(artifact["executable"]).resolve()
            for line in ordinary_run.stdout.splitlines()
            if line.startswith("{")
            for artifact in [json.loads(line)]
            if artifact.get("reason") == "compiler-artifact"
            and artifact.get("profile", {}).get("test")
            and artifact.get("executable")
        ]
        assert len(ordinary) == 2
        assert all(path.is_relative_to((fixture / "target").resolve()) and os.access(path, os.X_OK)
                   for path in ordinary)
        ordinary_hashes = {path: hashlib.sha256(path.read_bytes()).hexdigest() for path in ordinary}

        invalid_target = fixture_root / "invalid-target"
        invalid_target.mkdir()
        (invalid_target / "untrusted-object").write_text("must survive")
        try:
            module.preflight_coverage_target(invalid_target)
        except subprocess.CalledProcessError:
            pass
        else:
            raise AssertionError("invalid existing coverage cache accepted")
        assert (invalid_target / "untrusted-object").read_text() == "must survive"
        absent_target = fixture_root / "absent-target"
        module.preflight_coverage_target(absent_target)

        coverage_target = fixture_root / "shared-coverage-target"
        cov_env = module.coverage_environment(coverage_target)
        assert Path(cov_env["CARGO_LLVM_COV_TARGET_DIR"]).resolve() == coverage_target.resolve()

        stale_messages = subprocess.run(
            ["cargo", "test", "--manifest-path", str(stale_fixture / "Cargo.toml"),
             "--features", "stale", "--no-run", "--message-format=json"],
            check=True, cwd=stale_fixture, env=cov_env,
            text=True, stdout=subprocess.PIPE).stdout
        stale_binaries = {Path(item["executable"]).resolve()
                          for item in map(json.loads, stale_messages.splitlines())
                          if item.get("reason") == "compiler-artifact" and item.get("executable")
                          and item.get("profile", {}).get("test") is True}
        assert stale_binaries

        artifacts, coverage_binary = module.capture_workspace_executables(cov_env)
        current_binaries = {Path(item["path"]) for item in artifacts}
        assert len(current_binaries) == 2
        assert {item["targetKind"][0] for item in artifacts} == {"lib", "bin"}
        assert stale_binaries.isdisjoint(current_binaries)
        assert all(path.is_file() for path in stale_binaries)
        discovered = {path.resolve() for path in coverage_target.rglob("*")
                      if path.is_file() and os.access(path, os.X_OK)}
        assert stale_binaries < discovered and current_binaries <= discovered

        baseline = fixture_root / "baseline"; baseline.mkdir()
        baseline_env = dict(cov_env)
        baseline_env["LLVM_PROFILE_FILE"] = str(baseline / "%p-%18m.profraw")
        cohort = module.execute_ordinary_and_isolated(
            "coverage", coverage_binary, env=baseline_env, raw_dir=baseline)
        assert cohort["names"] == list(module.ISOLATED_TESTS)
        assert cohort["executionsPerTest"] == 1 and cohort["rawProfileCount"] == 1
        assert len(list(baseline.glob("*.profraw"))) > cohort["rawProfileCount"]

        worker = fixture_root / "worker"
        module.verify_instrumented_binary(coverage_binary, cov_env, worker)
        assert list(worker.glob("*.profraw"))
        target = Path(cov_env["CARGO_LLVM_COV_TARGET_DIR"]).resolve()

        standard_source = fixture_root / "standard-source-target"
        standard_deps = standard_source / "debug/deps"
        standard_deps.mkdir(parents=True)
        standard_artifacts = []
        for artifact in artifacts:
            source = Path(artifact["path"])
            destination = standard_deps / source.name
            shutil.copy2(source, destination)
            standard_artifacts.append(artifact | module.file_identity(destination))
        standard_report_target = fixture_root / "standard-report-target"
        standard_report_target.mkdir()
        standard_staged = module.stage_report_executables(
            standard_source, standard_report_target, standard_artifacts)
        assert {Path(item["path"]).relative_to(standard_report_target.resolve())
                for item in standard_staged} == {
                    Path(item["path"]).relative_to(standard_source.resolve())
                    for item in standard_artifacts}

        build_layout_artifacts = []
        for index, artifact in enumerate(artifacts, start=1):
            source = Path(artifact["path"])
            destination = target / "debug/build/llvm-cov-discovery-fixture" \
                / f"{index:016x}" / "out" / source.name
            destination.parent.mkdir(parents=True)
            destination.write_bytes(source.read_bytes())
            destination.chmod(artifact["mode"])
            relocated = dict(artifact)
            relocated.update(module.file_identity(destination))
            build_layout_artifacts.append(relocated)
        artifacts = build_layout_artifacts
        assert all("/debug/build/llvm-cov-discovery-fixture/" in item["path"]
                   and "/out/" in item["path"] for item in artifacts)

        for incidental_profile in target.glob("*.profraw"):
            incidental_profile.unlink()
        report_path = fixture_root / "coverage.lcov"

        def contaminated_report():
            return subprocess.run(
                ["cargo", "llvm-cov", "report", "--manifest-path", manifest,
                 "--fail-under-lines", "90", "--ignore-filename-regex",
                 module.coverage_exclusion_regex(), "--lcov", "--output-path", str(report_path)],
                check=False, cwd=fixture, env=cov_env, stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL)

        contaminated, profile_count = module.with_report_profiles(
            target, [baseline, worker], "stale-object-proof", contaminated_report)
        assert contaminated.returncode != 0

        report_target = fixture_root / "private-report-target"
        official = module.report_lcov(cov_env, [baseline, worker],
                                      fixture_root / "production.lcov", "production",
                                      artifacts, report_target)
        assert official["lineFloor"] == 90 and official["rawProfiles"] == profile_count
        assert official["reporter"] == "cargo-llvm-cov" and not report_target.exists()
        official_sources = [line[3:] for line in (fixture_root / "production.lcov").read_text().splitlines()
                            if line.startswith("SF:")]
        assert any(Path(source).name == "lib.rs" for source in official_sources)
        assert any(Path(source).name == "main.rs" for source in official_sources)
        assert not any(Path(source).name == "test_support.rs" for source in official_sources)

        collision_source = target / "debug/build/llvm-cov-discovery-fixture" \
            / f"{99:016x}" / "out" / Path(artifacts[0]["path"]).name
        collision_source.parent.mkdir(parents=True)
        collision_source.write_bytes(Path(artifacts[0]["path"]).read_bytes())
        collision_source.chmod(artifacts[0]["mode"])
        collision_artifact = dict(artifacts[0])
        collision_artifact.update(module.file_identity(collision_source))
        collision_target = fixture_root / "collision-report-target"
        try:
            module.report_lcov(cov_env, [baseline, worker], fixture_root / "collision.lcov",
                               "collision", [artifacts[0], collision_artifact], collision_target)
        except ValueError as error:
            assert "duplicate staged report executable" in str(error)
        else:
            raise AssertionError("Cargo v2 report basename collision accepted")
        assert not collision_target.exists()

        for path, digest in ordinary_hashes.items():
            assert path.is_file() and hashlib.sha256(path.read_bytes()).hexdigest() == digest

        proof_path = fixture_root / "execution-proof.json"
        proof_plan = plan(1)
        proof_profiles = {"coverage": {"result": "completed"}}
        module.write_execution_proof(
            proof_path, "a" * 40, "b" * 40, {"cargo": "cargo fixture", "rustc": "rustc fixture"},
            proof_plan, proof_profiles, artifacts, [baseline, worker])
        proof = json.loads(proof_path.read_text())
        assert proof["source"] == "a" * 40 and proof["tree"] == "b" * 40
        assert proof["completedProfiles"] == proof_profiles
        assert len(proof["workspaceExecutables"]) == 2 and len(proof["rawProfiles"]) == 2

        json_path = fixture_root / "coverage.json"
        def json_report():
            return subprocess.run(
                ["cargo", "llvm-cov", "report", "--manifest-path", manifest, "--json",
                 "--summary-only", "--output-path", str(json_path)], check=True, cwd=fixture,
                env=cov_env, stdout=subprocess.DEVNULL)
        module.with_report_profiles(target, [baseline, worker], "actual-json", json_report)
        llvm_json = json.loads(json_path.read_text())
        assert set(llvm_json) == {"cargo_llvm_cov", "data", "type", "version"}
        assert llvm_json["type"] == "llvm.coverage.json.export" and len(llvm_json["data"]) == 1

        def impossible_floor():
            return subprocess.run(
                ["cargo", "llvm-cov", "report", "--manifest-path", manifest,
                 "--fail-under-lines", "101", "--ignore-filename-regex",
                 module.coverage_exclusion_regex(), "--lcov", "--output-path",
                 str(fixture_root / "impossible.lcov")],
                check=False, cwd=fixture, env=cov_env, stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL)
        failed, _ = module.with_report_profiles(
            target, [baseline, worker], "floor-rejection", impossible_floor)
        assert failed.returncode != 0

        (target / "grenadiers-local-server-abandoned-0-0.profraw").write_bytes(b"owned stale")
        module.with_report_profiles(target, [baseline, worker], "stale-recovery", lambda: None)
        assert not list(target.glob("*.profraw"))

        foreign = target / "foreign.profraw"; foreign.write_bytes(b"not accepted")
        try:
            module.with_report_profiles(target, [baseline, worker], "contaminated", lambda: None)
        except ValueError as error:
            assert "contaminate" in str(error)
        else:
            raise AssertionError("unowned report profile accepted")
        foreign.unlink()

        late = target / "late.profraw"
        try:
            module.with_report_profiles(
                target, [baseline, worker], "late-change", lambda: late.write_bytes(b"late profile"))
        except ValueError as error:
            assert "changed during report" in str(error)
        else:
            raise AssertionError("late report profile accepted")
        late.unlink()

        preexisting_target = fixture_root / "preexisting-report-target"
        preexisting_target.mkdir()
        marker = preexisting_target / "marker"
        marker.write_text("preserve me")
        try:
            module.report_lcov(cov_env, [baseline, worker], fixture_root / "preexisting.lcov",
                               "preexisting", artifacts, preexisting_target)
        except ValueError as error:
            assert "must be fresh" in str(error)
        else:
            raise AssertionError("preexisting report target accepted")
        assert marker.read_text() == "preserve me"

        symlink_target = fixture_root / "symlink-report-target"
        symlink_target.symlink_to(preexisting_target, target_is_directory=True)
        try:
            module.report_lcov(cov_env, [baseline, worker], fixture_root / "symlink.lcov",
                               "symlink", artifacts, symlink_target)
        except ValueError as error:
            assert "must be fresh" in str(error)
        else:
            raise AssertionError("symlink report target accepted")
        assert symlink_target.is_symlink() and marker.read_text() == "preserve me"

        outside_artifact = module.file_identity(ordinary[0])
        malformed_target = fixture_root / "malformed-report-target"
        try:
            module.report_lcov(cov_env, [baseline, worker], fixture_root / "malformed.lcov",
                               "malformed", [artifacts[0], outside_artifact], malformed_target)
        except ValueError as error:
            assert "outside coverage target" in str(error)
        else:
            raise AssertionError("out-of-target report executable accepted")
        assert not malformed_target.exists()

        cleanup_target = fixture_root / "failed-report-target"
        original_run = module.run
        def failing_report_run(command, **kwargs):
            if command[:3] == ["cargo", "llvm-cov", "report"]:
                for key in ("CARGO_TARGET_DIR", "CARGO_LLVM_COV_TARGET_DIR",
                            "CARGO_BUILD_BUILD_DIR", "CARGO_LLVM_COV_BUILD_DIR"):
                    assert Path(kwargs["env"][key]).resolve() == cleanup_target.resolve()
                staged_binary = cleanup_target / "debug/deps" / Path(artifacts[0]["path"]).name
                assert not (cleanup_target
                            / Path(artifacts[0]["path"]).relative_to(target)).exists()
                staged_binary.write_bytes(staged_binary.read_bytes() + b"report mutation")
                return subprocess.CompletedProcess(command, 0)
            return original_run(command, **kwargs)
        module.run = failing_report_run
        try:
            try:
                module.report_lcov(cov_env, [baseline, worker], fixture_root / "failed.lcov",
                                   "failed", artifacts, cleanup_target)
            except ValueError as error:
                assert "changed" in str(error)
            else:
                raise AssertionError("staged report executable mutation accepted")
            assert not cleanup_target.exists()
        finally:
            module.run = original_run

        mutated = Path(artifacts[0]["path"])
        original_bytes = mutated.read_bytes()
        mutated.write_bytes(original_bytes + b"mutation")
        try:
            module.verify_file_identities(artifacts)
        except ValueError as error:
            assert "changed" in str(error)
        else:
            raise AssertionError("workspace executable mutation accepted")
        mutated.write_bytes(original_bytes)
        mutated.chmod(artifacts[0]["mode"])
        module.verify_file_identities(artifacts)
    finally:
        module.ROOT = original_root
        module.HEAVY_TEST = original_heavy
        module.ISOLATED_TESTS = original_isolated
        module.INSTRUMENTATION_PROBE_TEST = original_probe
print("LOCAL_SERVER_PARALLEL_TESTS_PASS")
