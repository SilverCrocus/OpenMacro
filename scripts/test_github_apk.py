"""Release guardrails for the APK offered to existing GitHub installations."""
from io import BytesIO
import unittest
from xml.etree import ElementTree as ET
from zipfile import ZipFile

from github_apk import ANDROID, MACHINE, check_manifest, check_native
from test_android_library import library


def manifest():
    return ET.fromstring("""
        <manifest package="dev.openmacro.app" xmlns:a="http://schemas.android.com/apk/res/android"
                  a:versionName="0.12.0" a:versionCode="1200">
            <uses-sdk a:minSdkVersion="26"/>
            <uses-permission a:name="android.permission.REQUEST_INSTALL_PACKAGES"/>
            <application a:allowBackup="false"/>
        </manifest>
    """)


class GitHubApkTests(unittest.TestCase):
    def test_version_and_identity(self):
        root = manifest()
        check_manifest(root, "0.12.0", "1200")
        for attribute, value in [("package", "org.example"),
                                 (ANDROID + "versionName", "0.11.0"),
                                 (ANDROID + "versionCode", "1")]:
            with self.subTest(attribute=attribute), self.assertRaises(SystemExit):
                root = manifest()
                root.set(attribute, value)
                check_manifest(root, "0.12.0", "1200")

    def test_debug_and_backup_defaults(self):
        for flag in ("debuggable", "testOnly", "allowBackup"):
            with self.subTest(flag=flag), self.assertRaisesRegex(SystemExit, flag):
                root = manifest()
                root.find("application").set(ANDROID + flag, "true")
                check_manifest(root, "0.12.0", "1200")
        root = manifest()
        del root.find("application").attrib[ANDROID + "allowBackup"]
        with self.assertRaisesRegex(SystemExit, "allowBackup"):
            check_manifest(root, "0.12.0", "1200")

    def test_installer_and_storage_permissions(self):
        root = manifest()
        ET.SubElement(root, "uses-permission-sdk-23",
                      {ANDROID + "name": "android.permission.MANAGE_EXTERNAL_STORAGE"})
        with self.assertRaisesRegex(SystemExit, "MANAGE_EXTERNAL_STORAGE"):
            check_manifest(root, "0.12.0", "1200")
        root.remove(root.find("uses-permission"))
        with self.assertRaisesRegex(SystemExit, "installer"):
            check_manifest(root, "0.12.0", "1200")

    def test_updater_and_cpu(self):
        updater = b"Check for updates MANAGE_UNKNOWN_APP_SOURCES"
        for abi, machine in MACHINE.items():
            for cpu, text, issue in [(machine, updater, None), (0, updater, "CPU"),
                                     (machine, b"", "updater"),
                                     (machine, updater + b"Supporter preview", "preview")]:
                with self.subTest(abi=abi, issue=issue):
                    data = library()
                    data[18:20] = cpu.to_bytes(2, "little")
                    archive = BytesIO()
                    with ZipFile(archive, "w") as out:
                        out.writestr(f"lib/{abi}/libmain.so", data + text)
                    with ZipFile(archive) as apk:
                        if issue is None:
                            check_native(apk, abi)
                        else:
                            with self.assertRaisesRegex(SystemExit, issue):
                                check_native(apk, abi)


if __name__ == "__main__":
    unittest.main()
