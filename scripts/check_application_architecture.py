#!/usr/bin/env python3
"""Validate cross-file application architecture relationships."""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
APPLICATION = ROOT / "crates" / "application"


def rust_files(path: Path) -> list[Path]:
    return sorted(path.rglob("*.rs"))


def dto_types() -> set[str]:
    pattern = re.compile(r"\bpub\s+struct\s+([A-Za-z_][A-Za-z0-9_]*)\b")
    return {
        match.group(1)
        for dto_root in ("request-dtos", "response-dtos")
        for source in rust_files(APPLICATION / dto_root / "src")
        for match in pattern.finditer(source.read_text())
    }


def check_flat_services(errors: list[str]) -> None:
    source_root = APPLICATION / "services" / "src"
    for source in rust_files(source_root):
        if len(source.relative_to(source_root).parts) != 1:
            errors.append(
                f"application service source must be root-level: {source.relative_to(ROOT)}"
            )


def check_service_ownership(errors: list[str]) -> None:
    source_root = APPLICATION / "services" / "src"
    service_pattern = re.compile(r"\bpub\s+struct\s+(?P<service>\w+Service)\b")
    for source in rust_files(source_root):
        text = source.read_text()
        service = service_pattern.search(text)
        if service is None:
            continue
        implementation = re.search(
            rf"\bimpl\s+{re.escape(service.group('service'))}\b\s*\{{(?P<body>.*?)\}}",
            text,
            re.DOTALL,
        )
        if implementation is None or not re.search(
            r"\bpub\s+fn\s+new\s*\(", implementation.group("body")
        ):
            errors.append(
                f"service must own its constructor: {source.relative_to(ROOT)}"
            )
        if re.search(r"(?m)^\s*use\s+super::", text):
            errors.append(
                f"service must not import a parent helper: {source.relative_to(ROOT)}"
            )


def check_port_dto_pairs(errors: list[str]) -> None:
    port_root = APPLICATION / "ports-inbound" / "src"
    known_dtos = dto_types()
    trait_pattern = re.compile(
        r"trait\s+(?P<port>[A-Za-z_][A-Za-z0-9_]*)Port\s*\{(?P<body>.*?)\}",
        re.DOTALL,
    )
    execute_pattern = re.compile(
        r"fn\s+execute\s*\(\s*&self\s*,\s*\w+\s*:\s*(?P<request>[A-Za-z_][A-Za-z0-9_:]*)\s*\)"
        r"\s*->\s*Result\s*<\s*(?P<response>[A-Za-z_][A-Za-z0-9_:]*)\s*,"
    )
    for source in rust_files(port_root):
        text = source.read_text()
        for trait in trait_pattern.finditer(text):
            execute = execute_pattern.search(trait.group("body"))
            if execute is None:
                continue
            request = execute.group("request").split("::")[-1]
            response = execute.group("response").split("::")[-1]
            port = trait.group("port")
            expected = {
                "request": f"{port}Request",
                "response": f"{port}Response",
            }
            for role, dto in (("request", request), ("response", response)):
                if dto != expected[role]:
                    errors.append(
                        f"{source.relative_to(ROOT)}::{trait.group('port')}Port "
                        f"must use a {role} DTO, found {dto}"
                    )
                elif dto not in known_dtos:
                    errors.append(
                        f"{source.relative_to(ROOT)}::{trait.group('port')}Port "
                        f"references missing DTO {dto}"
                    )


def check_test_mirrors(errors: list[str]) -> None:
    for crate in sorted(APPLICATION.iterdir()):
        source_root = crate / "src"
        test_root = crate / "tests"
        if not source_root.is_dir() or not test_root.is_dir():
            continue
        for test in rust_files(test_root):
            relative = test.relative_to(test_root)
            expected_source = source_root / relative
            if not expected_source.is_file():
                errors.append(
                    f"integration test {test.relative_to(ROOT)} must mirror "
                    f"{expected_source.relative_to(ROOT)}"
                )


def main() -> int:
    errors: list[str] = []
    check_flat_services(errors)
    check_service_ownership(errors)
    check_port_dto_pairs(errors)
    check_test_mirrors(errors)
    if errors:
        print("Application architecture violations:", file=sys.stderr)
        print("\n".join(f"- {error}" for error in errors), file=sys.stderr)
        return 1
    print("Application architecture structure is valid.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
