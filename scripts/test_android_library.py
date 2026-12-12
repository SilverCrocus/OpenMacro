"""Small synthetic ELF headers for the shared APK and bundle check."""
import struct
import unittest

from android_library import check_library


def library(tag=0x60000011, alignment=16384):
    data = bytearray(208)
    data[:6] = b"\x7fELF\x02\x01"
    struct.pack_into("<Q", data, 32, 64)
    struct.pack_into("<HH", data, 54, 56, 2)
    struct.pack_into("<I44xQ", data, 64, 1, alignment)
    struct.pack_into("<I4xQ16xQ", data, 120, 2, 176, 32)
    struct.pack_into("<QQ", data, 176, tag, 4096)
    return data


class AndroidLibraryTests(unittest.TestCase):
    def test_android_packed_relocations_allowed(self):
        check_library(library(), "libmain.so")

    def test_android_8_cannot_read_either_relr_tag(self):
        for tag in (0x6fffe000, 36):
            with self.subTest(tag=tag), self.assertRaisesRegex(SystemExit, "RELR"):
                check_library(library(tag), "libmain.so")

    def test_still_requires_16kb_alignment(self):
        with self.assertRaisesRegex(SystemExit, "alignment"):
            check_library(library(alignment=4096), "libmain.so")

    def test_truncated_dynamic_table(self):
        with self.assertRaisesRegex(SystemExit, "dynamic table"):
            check_library(library()[:-1], "libmain.so")
