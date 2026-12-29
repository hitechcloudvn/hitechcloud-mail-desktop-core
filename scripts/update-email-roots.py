#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Writes the certificate authorities Mozilla trusts for email but not for websites.

    scripts/update-email-roots.py [certdata.txt]

Reads NSS's certdata.txt (the file given, else downloaded from Mozilla) and writes
crates/hitechcloud-mail-core/src/smime/email_roots.pem, which `smime::trust` adds where the
system's own list has only the authorities for websites. Left out: an authority also trusted
for websites (that list has it), and one Mozilla stopped trusting for new email certificates.
"""

import base64
import hashlib
import re
import sys
import textwrap
import urllib.request
from pathlib import Path

URL = "https://hg-edge.mozilla.org/projects/nss/raw-file/tip/lib/ckfw/builtins/certdata.txt"
OUT = (
    Path(__file__).resolve().parents[1]
    / "crates/hitechcloud-mail-core/src/smime/email_roots.pem"
)
DELEGATOR = "CKT_NSS_TRUSTED_DELEGATOR"


def objects(text):
    """Each object as its attributes: bytes for MULTILINE_OCTAL, text otherwise."""
    found, lines = [], iter(text.splitlines())
    for line in lines:
        if line.startswith("CKA_CLASS "):
            found.append({})
        match = re.match(r"(CKA_\w+)\s+(\w+)\s*(.*)", line)
        if not match or not found:
            continue
        name, kind, value = match.groups()
        if kind == "MULTILINE_OCTAL":
            octal = ""
            for line in lines:
                if line.strip() == "END":
                    break
                octal += line
            value = bytes(int(o, 8) for o in re.findall(r"\\([0-7]{3})", octal))
        found[-1][name] = value if value != "" else kind
    return found


def main():
    if len(sys.argv) > 1:
        text = Path(sys.argv[1]).read_text("utf-8")
    else:
        with urllib.request.urlopen(URL, timeout=60) as answer:
            text = answer.read().decode("utf-8")
    everything = objects(text)
    trust = {
        o["CKA_CERT_SHA1_HASH"]: o for o in everything if "CKA_CERT_SHA1_HASH" in o
    }
    roots = []
    for o in everything:
        der = o.get("CKA_VALUE")
        if not isinstance(der, bytes):
            continue
        given = trust.get(hashlib.sha1(der).digest(), {})
        email = given.get("CKA_TRUST_EMAIL_PROTECTION") == DELEGATOR
        web = given.get("CKA_TRUST_SERVER_AUTH") == DELEGATOR
        ended = isinstance(o.get("CKA_NSS_EMAIL_DISTRUST_AFTER"), bytes)
        if email and not web and not ended:
            roots.append((o["CKA_LABEL"].strip('"'), der))
    if not roots:
        sys.exit("No authority for email alone in certdata.txt: has its format changed?")
    roots.sort(key=lambda root: root[0].lower())
    pem = [
        "# The certificate authorities Mozilla trusts for email but not for websites, from\n"
        "# NSS's certdata.txt (Mozilla Public License 2.0, https://mozilla.org/MPL/2.0/).\n"
        "# Written by scripts/update-email-roots.py: don't edit by hand.\n"
    ]
    for label, der in roots:
        body = "\n".join(textwrap.wrap(base64.b64encode(der).decode(), 64))
        pem.append(
            f"\n# {label}\n# SHA-256 {hashlib.sha256(der).hexdigest()}\n"
            f"-----BEGIN CERTIFICATE-----\n{body}\n-----END CERTIFICATE-----\n"
        )
    OUT.write_text("".join(pem), "utf-8")
    print(f"{len(roots)} authorities written to {OUT}")


if __name__ == "__main__":
    main()
