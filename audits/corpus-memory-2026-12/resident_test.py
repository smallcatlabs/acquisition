#!/usr/bin/env python3
"""What `resident.py` parses on the systems this Mac cannot run it on,
checked against each format's own documented sample:

    python3 -I audits/corpus-memory-2026-12/resident_test.py

Linux's are pasted from proc_pid_status(5) (man-pages, its `cat
/proc/$$/status` example) and from the kernel's
Documentation/filesystems/proc.rst (its /proc/PID/smaps example, whose
fields smaps_rollup sums under one `[rollup]` line). Windows' is the line
`ConvertTo-Json -Compress` prints for one object of the three properties
`resident.WINDOWS` selects, which System.Diagnostics.Process documents as
Int64 byte counts: written by hand, so it checks the parse and not
PowerShell.
"""
import importlib.util
import os
import textwrap
import unittest

spec = importlib.util.spec_from_file_location("resident", os.path.join(os.path.dirname(__file__), "resident.py"))
resident = importlib.util.module_from_spec(spec)
spec.loader.exec_module(resident)

STATUS = textwrap.dedent("""\
    Name:   bash
    Umask:  0022
    State:  S (sleeping)
    Tgid:   17248
    Ngid:   0
    Pid:    17248
    PPid:   17200
    TracerPid:      0
    Uid:    1000    1000    1000    1000
    Gid:    100     100     100     100
    FDSize: 256
    Groups: 16 33 100
    NStgid: 17248
    NSpid:  17248
    NSpgid: 17248
    NSsid:  17200
    VmPeak:     131168 kB
    VmSize:     131168 kB
    VmLck:           0 kB
    VmPin:           0 kB
    VmHWM:       13484 kB
    VmRSS:       13484 kB
    RssAnon:     10264 kB
    RssFile:      3220 kB
    RssShmem:        0 kB
    VmData:      10332 kB
    VmStk:         136 kB
    VmExe:         992 kB
    VmLib:        2104 kB
    VmPTE:          76 kB
    VmPMD:          12 kB
    VmSwap:          0 kB
    HugetlbPages:          0 kB        # 4.4
    CoreDumping:   0                       # 4.15
    Threads:        1
    SigQ:   0/3067
    """)

ROLLUP = textwrap.dedent("""\
    08048000-080bc000 r-xp 00000000 03:02 13130      [rollup]
    Size:               1084 kB
    KernelPageSize:        4 kB
    MMUPageSize:           4 kB
    Rss:                 892 kB
    Pss:                 374 kB
    Pss_Dirty:             0 kB
    Shared_Clean:        892 kB
    Shared_Dirty:          0 kB
    Private_Clean:         0 kB
    Private_Dirty:         0 kB
    Referenced:          892 kB
    Anonymous:             0 kB
    KSM:                   0 kB
    LazyFree:              0 kB
    AnonHugePages:         0 kB
    FilePmdMapped:         0 kB
    ShmemPmdMapped:        0 kB
    Shared_Hugetlb:        0 kB
    Private_Hugetlb:       0 kB
    Swap:                  0 kB
    SwapPss:               0 kB
    Locked:                0 kB
    THPeligible:           0
    """)


class Parsing(unittest.TestCase):
    def test_linux_reads_its_four_fields_in_bytes(self):
        got = resident.linux_reading(STATUS, ROLLUP)
        self.assertEqual((got["dirty"], got["swapped"], got["peak"], got["rss"]),
                         (0, 0, 13484 * 1024, 13484 * 1024))
        self.assertIn("Private_Dirty", got["count"])

    def test_linux_reads_swap_not_swappss_nor_vmswap(self):
        rollup = ROLLUP.replace("Private_Dirty:         0", "Private_Dirty:       812").replace(
            "Swap:                  0", "Swap:                 64")
        got = resident.linux_reading(STATUS, rollup)
        self.assertEqual((got["dirty"], got["swapped"]), (812 * 1024, 64 * 1024))

    def test_windows_reads_private_bytes_and_the_peak_working_set(self):
        got = resident.windows_reading(
            '{"PrivateMemorySize64":104857600,"PeakWorkingSet64":157286400,"WorkingSet64":94371840}\r\n')
        self.assertEqual((got["dirty"], got["swapped"], got["peak"], got["rss"]),
                         (104857600, None, 157286400, 94371840))
        self.assertIn("PrivateMemorySize64", got["count"])

    def test_the_bar_reads_dirty_with_what_was_swapped(self):
        self.assertEqual(resident.held({"dirty": 5, "swapped": None}), 5)
        self.assertEqual(resident.held({"dirty": 5, "swapped": 2}), 7)


class Staging(unittest.TestCase):
    """A landing's stage ends where its asking fails: it lets no example
    go and waits on nothing, so the caller's cleanup stops both children."""

    def test_a_named_that_fails_first_fails_the_stage(self):
        class Program:
            def ask(self, name):
                raise OSError("the program answered 500")

        class Example:
            went = False

            def go(self):
                Example.went = True

        with self.assertRaises(SystemExit) as failed:
            resident.stage(Program(), Example(), lambda: 0)
        self.assertIn("`named` failed", str(failed.exception))
        self.assertFalse(Example.went)


if __name__ == "__main__":
    unittest.main()
