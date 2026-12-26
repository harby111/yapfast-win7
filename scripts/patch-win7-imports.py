#!/usr/bin/env python3
"""Redirect the Windows 8+ Shcore API-set import to Yapfast's local shim."""

from pathlib import Path
import struct
import sys

OLD_NAME = b"api-ms-win-shcore-scaling-l1-1-1.dll"
NEW_NAME = b"yapfast-shcore.dll"


def fail(message):
    raise SystemExit(f"patch-win7-imports: {message}")


def rva_to_offset(rva, sections):
    for virtual_address, virtual_size, raw_offset, raw_size in sections:
        span = max(virtual_size, raw_size)
        if virtual_address <= rva < virtual_address + span:
            delta = rva - virtual_address
            if delta >= raw_size:
                fail(f"RVA 0x{rva:x} points outside section raw data")
            return raw_offset + delta
    fail(f"could not map RVA 0x{rva:x} to a file offset")


def patch_executable(path):
    data = bytearray(path.read_bytes())
    if data[:2] != b"MZ":
        fail(f"{path} is not a PE file")
    pe_offset = struct.unpack_from("<I", data, 0x3C)[0]
    if data[pe_offset : pe_offset + 4] != b"PE\0\0":
        fail(f"{path} has an invalid PE signature")

    file_header = pe_offset + 4
    section_count = struct.unpack_from("<H", data, file_header + 2)[0]
    optional_size = struct.unpack_from("<H", data, file_header + 16)[0]
    optional = file_header + 20
    magic = struct.unpack_from("<H", data, optional)[0]
    if magic == 0x20B:  # PE32+
        directory_count_offset = optional + 108
        directories = optional + 112
    elif magic == 0x10B:  # PE32
        directory_count_offset = optional + 92
        directories = optional + 96
    else:
        fail(f"unsupported PE optional-header magic 0x{magic:x}")

    directory_count = struct.unpack_from("<I", data, directory_count_offset)[0]
    if directory_count <= 1:
        fail("PE has no import data directory")
    import_rva, import_size = struct.unpack_from("<II", data, directories + 8)
    if not import_rva or not import_size:
        fail("PE has no import table")
    import_offset = None

    section_table = optional + optional_size
    sections = []
    for index in range(section_count):
        base = section_table + index * 40
        virtual_size, virtual_address, raw_size, raw_offset = struct.unpack_from(
            "<IIII", data, base + 8
        )
        sections.append((virtual_address, virtual_size, raw_offset, raw_size))
    import_offset = rva_to_offset(import_rva, sections)

    replaced = 0
    descriptor_limit = import_offset + import_size
    for descriptor in range(import_offset, descriptor_limit, 20):
        if descriptor + 20 > len(data):
            fail("truncated import descriptor")
        name_rva = struct.unpack_from("<I", data, descriptor + 12)[0]
        if name_rva == 0:
            break
        name_offset = rva_to_offset(name_rva, sections)
        end = data.find(b"\0", name_offset)
        if end < 0:
            fail("unterminated imported DLL name")
        imported_name = bytes(data[name_offset:end])
        if imported_name.lower() == OLD_NAME:
            old_length = end - name_offset + 1
            replacement = NEW_NAME + b"\0"
            if len(replacement) > old_length:
                fail("replacement DLL name does not fit the existing PE string")
            data[name_offset : name_offset + old_length] = replacement.ljust(
                old_length, b"\0"
            )
            replaced += 1

    if replaced:
        path.write_bytes(data)
        print(f"Redirected {replaced} Shcore import descriptor(s) to {NEW_NAME.decode()}")
    else:
        print("No Shcore API-set import found; no PE rewrite was needed")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        fail("usage: patch-win7-imports.py <yapfast.exe>")
    patch_executable(Path(sys.argv[1]))
