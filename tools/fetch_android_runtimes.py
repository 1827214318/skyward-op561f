#!/usr/bin/env python3
"""Fetch and verify the Android runtimes used by the Ubuntu arm64 build."""
import argparse
import base64
import hashlib
import json
from pathlib import Path
import urllib.request

REVISION = '70a12c4fe88940ab2b0e6d763492dffa2f07e15a'
BASE = ('https://android.googlesource.com/platform/prebuilts/clang/host/linux-x86/+/'
        + REVISION + '/clang-r547379/lib/clang/20/lib/linux/')
RUNTIMES = [
    ('libclang_rt.builtins-aarch64-android.a', 494190,
     '505546d045aaef0eb5d4254e7e85c9a2c9922f02f61c40d42e8382a31d2fe34b',
     'f1e74a79e5cc6f2e9dd858cab8e096b88eb69af7'),
    ('aarch64/libunwind.a', 92182,
     'de61d9ab76dcd9121dda8eb8e10abe1218986f9ea8f46534beb364f274720665',
     '3e685d04c355ea01b3bdf7759c75a9b474eb2c18'),
]


def verify(data, size, digest, blob):
    if len(data) != size or not data.startswith(b'!<arch>\n'):
        raise ValueError('Android runtime archive size/format mismatch')
    if hashlib.sha256(data).hexdigest() != digest:
        raise ValueError('Android runtime SHA-256 mismatch')
    if hashlib.sha1(b'blob ' + str(len(data)).encode() + b'\0' + data).hexdigest() != blob:
        raise ValueError('Android runtime Git object mismatch')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--out', required=True, type=Path, help='Clang resource directory')
    parser.add_argument('--verify-only', action='store_true', help='Check existing files without network or writes')
    args = parser.parse_args()
    provenance = []
    for name, size, digest, blob in RUNTIMES:
        path = args.out / 'lib/linux' / name
        url = BASE + name + '?format=TEXT'
        if path.is_file():
            data = path.read_bytes()
        elif args.verify_only:
            raise FileNotFoundError(path)
        else:
            with urllib.request.urlopen(url, timeout=60) as response:
                encoded = response.read(2 * size + 1024)
            data = base64.b64decode(encoded, validate=True)
        verify(data, size, digest, blob)
        if not args.verify_only and not path.exists():
            path.parent.mkdir(parents=True, exist_ok=True)
            with path.open('xb') as stream:
                stream.write(data)
        provenance.append({'path': 'lib/linux/' + name, 'source': url,
                           'bytes': size, 'sha256': digest, 'git_blob': blob})
        print('Verified:', name, digest)
    if not args.verify_only:
        (args.out / 'runtime-provenance.json').write_text(
            json.dumps(provenance, indent=2) + '\n', encoding='utf-8')


if __name__ == '__main__':
    main()
