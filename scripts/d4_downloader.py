"""Download Diablo IV's files from Blizzard's CDN, without the game or Battle.net installed.

    python scripts/d4_downloader.py info                                  # live build, and how big each part is
    python scripts/d4_downloader.py list "base/meta/*" --name "*barbarian*"
    python scripts/d4_downloader.py get base/CoreTOC.dat "koKR_Text/*"
    python scripts/d4_downloader.py get "base/pay*" --name "*barbarian*" --dry-run
    python scripts/d4_downloader.py get --all -o "D:/D4"                  # everything: hundreds of GB

A pattern is matched against the whole path, case ignored, and * crosses folders. Paths are the game's own:

    <file>                      the executable, DLLs and so on
    base/CoreTOC.dat ...        tables
    base/meta/<id>              an asset's definition       (<id>: its SNO id; CoreTOC.dat holds the names)
    base/payload/<id>           its full data (textures, meshes, sound)
    base/paylow/<id>            the same at low resolution
    base/child/<id>-<n>         its sub-parts
    koKR_Text/, koKR_Speech/, koKR_Base/ ...    the same folders for one language

--name matches an asset's name instead (combined with a pattern, both must match).

Files are written under .cache/<version>/files (-o changes it), decompressed, each checked against
its key. Resumable: a file already there with the right size is skipped, so run the same command again.
Indexes and manifests are kept in .cache/data; later runs reuse them.
Files encrypted with a key nobody gave are counted and left out; --keys names a text file with
"<key name> <key>" in hex on each line, the key name as this tool prints it and the game's
base/EncryptedNameDict-0x<key name>.dat have it, or with its bytes the other way round, as some lists do.

BLTE decoding, decryption and the VFS header come from cascette-py (Python 3.12+):

    pip install git+https://github.com/wowemulation-dev/cascette-py@5dcb29b7e08072198f7febeb40e334332a5cc8d1

Its VFS path reader is not used: it puts a "/" between any two pieces of a name (CoreTOC.dat comes out as
Co/reTOC/.dat), nor its downloader, which asks for one file per request.
"""

from __future__ import annotations

import argparse
import collections
import concurrent.futures as cf
import fnmatch
import hashlib
import logging
import os
import re
import shutil
import struct
import sys
import threading
import time
from dataclasses import dataclass, field
from pathlib import Path

try:
    import httpx
    import structlog
    from cascette_tools.formats.blte import TACTKeyStore, decompress_blte
    from cascette_tools.formats.tvfs import TVFSV3Parser
except ImportError as e:
    sys.exit(f"{e}\nInstall cascette-py first:\n  pip install git+https://github.com/wowemulation-dev/"
             "cascette-py@5dcb29b7e08072198f7febeb40e334332a5cc8d1")

structlog.configure(wrapper_class=structlog.make_filtering_bound_logger(logging.ERROR))

ROOT = Path(__file__).resolve().parent.parent
CACHE = ROOT / ".cache"
PATCH = "http://{region}.patch.battle.net:1119/{product}/{what}"
PRODUCT = "fenris"
KEY = 9  # the VFS names a blob by the first 9 bytes of its 16-byte key

MERGE_GAP = 256 << 10  # neighbours in an archive this close are fetched in one request
MERGE_MAX = 16 << 20
TRIES = 5

SNO_PATH = re.compile(r"(?:^|/)(?:meta|payload|paylow|child)/(\d+)(?:-\d+)?$")
NO_KEY = re.compile(r"Encryption key not found: ([0-9a-f]+)")


def say(text: str) -> None:
    print(text, file=sys.stderr, flush=True)


def human(n: float) -> str:
    for unit in ("B", "KB", "MB", "GB"):
        if n < 1000:
            return f"{n:.0f} {unit}" if unit == "B" else f"{n:.1f} {unit}"
        n /= 1000
    return f"{n:.2f} TB"


# --- CDN --------------------------------------------------------------------

class Cdn:
    def __init__(self, region: str, jobs: int):
        self.http = httpx.Client(timeout=60, follow_redirects=True, limits=httpx.Limits(max_connections=jobs + 4))
        versions = self.patch_table(region, "versions", "Region")
        cdns = self.patch_table(region, "cdns", "Name")
        self.version = versions["VersionsName"]
        self.build_key, self.cdn_key = versions["BuildConfig"], versions["CDNConfig"]
        self.path, self.hosts = cdns["Path"], cdns["Hosts"].split()

    def patch_table(self, region: str, what: str, column: str) -> dict[str, str]:
        r = self.http.get(PATCH.format(region=region, product=PRODUCT, what=what))
        r.raise_for_status()
        lines = [line for line in r.text.splitlines() if line and not line.startswith("#")]
        names = [c.split("!")[0] for c in lines[0].split("|")]
        for line in lines[1:]:
            row = dict(zip(names, line.split("|")))
            if row[column] == region:
                return row
        raise RuntimeError(f"no {what} for region {region}")

    def get(self, kind: str, key: str, start: int = 0, size: int | None = None) -> bytes:
        """The object, or `size` bytes of it from `start`. Moves on to the next host when one fails."""
        name = f"{self.path}/{kind}/{key[:2]}/{key[2:4]}/{key}"
        headers = {} if size is None else {"Range": f"bytes={start}-{start + size - 1}"}
        last: Exception | None = None
        missing = set()
        for attempt in range(TRIES):
            host = self.hosts[attempt % len(self.hosts)]
            if host in missing:
                continue
            try:
                r = self.http.get(f"http://{host}/{name}", headers=headers)
                if r.status_code == 404:
                    missing.add(host)
                r.raise_for_status()
                if size is not None and (r.status_code != 206 or len(r.content) != size):
                    raise OSError(f"asked {host} for {size} bytes, got {len(r.content)} (HTTP {r.status_code})")
                return r.content
            except (httpx.HTTPError, OSError) as e:
                last = e
            if len(missing) == len(self.hosts):
                break
            if host not in missing:
                time.sleep(1 + attempt)
        raise RuntimeError(f"{name}: {last}")

    def cached(self, kind: str, key: str, check: bool = False) -> bytes:
        path = CACHE / "data" / key[:2] / key
        if path.exists():
            return path.read_bytes()
        data = self.get(kind, key)
        if check:
            verify(data, bytes.fromhex(key.removesuffix(".index")))
        write_whole(path, data)
        return data

    def config(self, key: str) -> dict[str, list[str]]:
        text = self.cached("config", key).decode("utf-8", errors="replace")
        return {k: v.split() for k, sep, v in (line.partition(" = ") for line in text.splitlines()) if sep}


def write_whole(path: Path, data: bytes) -> None:
    """Through a temporary name, so an interrupted write never looks complete."""
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp = path.with_name(f"{path.name}.{os.getpid()}.{threading.get_ident()}.part")
    try:
        tmp.write_bytes(data)
        os.replace(tmp, path)
    finally:
        tmp.unlink(missing_ok=True)


def verify(blob: bytes, key: bytes) -> None:
    """A blob's key is the MD5 of its BLTE header, which holds the MD5 of every chunk (cascette checks those);
    with no header, the MD5 of all of it."""
    if blob[:4] != b"BLTE":
        raise ValueError(f"{key.hex()}: not BLTE")
    size = int.from_bytes(blob[4:8], "big")
    if not hashlib.md5(blob[:size] if size else blob).digest().startswith(key):
        raise ValueError(f"{key.hex()}: checksum does not match")


# --- VFS --------------------------------------------------------------------

@dataclass(slots=True)
class File:
    path: str
    key: bytes      # first KEY bytes of the blob's key
    size: int       # decompressed
    packed: int     # on the CDN


def vfs_paths(data: bytes, pos: int, end: int, prefix: bytes = b""):
    """(path, offset in the VFS table) for every file of a path table.

    A path is spelled over several nodes that share beginnings. A 0 byte before or after a piece of name is a
    "/", as is a piece followed by another with no value between; otherwise pieces join with nothing."""
    path = prefix
    while pos < end:
        if data[pos] == 0:
            path += b"/"
            pos += 1
        if pos < end and data[pos] != 0xFF:
            n = data[pos]
            path += data[pos + 1:pos + 1 + n]
            pos += 1 + n
        if pos < end and data[pos] == 0:
            path += b"/"
            pos += 1
        if pos >= end:
            break
        if data[pos] != 0xFF:
            if not path.endswith(b"/"):
                path += b"/"
            continue
        value = int.from_bytes(data[pos + 1:pos + 5], "big")
        pos += 5
        if value & 0x80000000:
            stop = pos + (value & 0x7FFFFFFF) - 4  # the length counts the value itself
            yield from vfs_paths(data, pos, stop, path)
            pos = stop
        else:
            yield path, value
        path = prefix


def parse_vfs(data: bytes, folder: str) -> list[File]:
    head = TVFSV3Parser()._parse_header(data)
    if head.ekey_size != KEY:
        raise ValueError(f"VFS keys are {head.ekey_size} bytes, expected {KEY}")
    width = head.cft_offs_size()
    files = []
    start = head.path_table_offset
    for raw, offset in vfs_paths(data, start, start + head.path_table_size):
        path = folder + raw.decode("utf-8", errors="replace").replace("\\", "/")
        at = head.vfs_table_offset + offset
        if data[at] != 1:
            # No file of the game is split over several blobs today.
            raise ValueError(f"{path}: made of {data[at]} spans, which this tool cannot join")
        size = int.from_bytes(data[at + 5:at + 9], "big")
        blob = head.cft_table_offset + int.from_bytes(data[at + 9:at + 9 + width], "big")
        files.append(File(path, data[blob:blob + KEY], size, int.from_bytes(data[blob + KEY:blob + KEY + 4], "big")))
    return files


def load_files(cdn: Cdn, build: dict[str, list[str]]) -> list[File]:
    manifests = {bytes.fromhex(v[1])[:KEY]: v[1] for k, v in build.items() if re.fullmatch(r"vfs-(root|\d+)", k)}

    def load(key: str, folder: str) -> list[File]:
        out = []
        for f in parse_vfs(decompress_blte(cdn.cached("data", key, check=True)), folder):
            nested = manifests.get(f.key)
            if nested:
                out += load(nested, f.path + "/")
            else:
                out.append(f)
        return out

    files = load(build["vfs-root"][1], "")
    # The root holds both a file "Base" and a folder "base", which Windows cannot tell apart.
    folders = {f.path.split("/")[0].lower() for f in files if "/" in f.path}
    for f in files:
        if f.path.lower() in folders:
            f.path += ".bin"
    return files


# --- where blobs are --------------------------------------------------------

@dataclass(slots=True)
class Place:
    key: bytes            # all 16 bytes
    archive: str | None   # None: an object of its own
    offset: int
    size: int


def index_entries(data: bytes):
    """(key, size, offset) from an archive index: pages of entries, then a 28-byte footer."""
    page, offset_bytes, size_bytes, key_bytes = data[-17], data[-16], data[-15], data[-14]
    if size_bytes != 4 or key_bytes != 16 or offset_bytes not in (0, 4):
        raise ValueError("archive index of an unknown layout")
    (left,) = struct.unpack("<I", data[-12:-8])
    entry = struct.Struct(">16sII" if offset_bytes else ">16sI")
    per_page = page * 1024 // entry.size
    pos = 0
    while left > 0:
        n = min(left, per_page)
        for row in entry.iter_unpack(data[pos:pos + n * entry.size]):
            yield row if offset_bytes else (*row, 0)
        left -= n
        pos += page * 1024


def locate(cdn: Cdn, config: dict[str, list[str]], wanted: set[bytes], jobs: int) -> dict[bytes, Place]:
    places: dict[bytes, Place] = {}
    sources = [(config["file-index"][0], True)] if "file-index" in config else []
    sources += [(a, False) for a in config["archives"]]
    with cf.ThreadPoolExecutor(jobs) as pool:
        blobs = pool.map(lambda s: cdn.cached("data", s[0] + ".index"), sources)
        for i, ((name, loose), data) in enumerate(zip(sources, blobs), 1):
            for key, size, offset in index_entries(data):
                short = key[:KEY]
                if short in wanted and short not in places:
                    places[short] = Place(key, None if loose else name, offset, size)
            if len(places) == len(wanted):
                pool.shutdown(wait=False, cancel_futures=True)
                break
            if i % 200 == 0:
                say(f"  indexes {i}/{len(sources)}")
    return places


# --- names ------------------------------------------------------------------

def parse_core_toc(data: bytes) -> dict[int, str]:
    """SNO id -> name. The same id is never used in two groups."""
    magic, n = struct.unpack_from("<II", data)
    if magic != 0xBCDE6611:
        raise ValueError(f"CoreTOC.dat starts with {magic:#x}, a layout this tool does not know")
    counts = struct.unpack_from(f"<{n}I", data, 8)
    offsets = struct.unpack_from(f"<{n}I", data, 8 + 4 * n)
    base = 8 + 16 * n + 4
    names = {}
    for count, offset in zip(counts, offsets):
        start = base + offset
        text = start + 12 * count
        for _group, sno, at in struct.iter_unpack("<III", data[start:text]):
            names[sno] = data[text + at:data.index(b"\0", text + at)].decode("utf-8", errors="replace")
    return names


def load_names(cdn: Cdn, config: dict[str, list[str]], files: list[File], jobs: int) -> dict[int, str]:
    toc = next(f for f in files if f.path == "base/CoreTOC.dat")
    path = CACHE / "data" / toc.key.hex()[:2] / toc.key.hex()
    if path.exists():
        blob = path.read_bytes()
    else:
        place = locate(cdn, config, {toc.key}, jobs).get(toc.key)
        if place is None:
            raise RuntimeError("CoreTOC.dat is in no index")
        blob = fetch(cdn, place.archive, [place])[0]
        verify(blob, place.key)
        write_whole(path, blob)
    return parse_core_toc(decompress_blte(blob))


def sno_name(path: str, names: dict[int, str]) -> str:
    m = SNO_PATH.search(path)
    return names.get(int(m[1]), "") if m else ""


# --- download ---------------------------------------------------------------

def fetch(cdn: Cdn, archive: str | None, places: list[Place]) -> list[bytes]:
    if archive is None:
        return [cdn.get("data", p.key.hex()) for p in places]
    start = places[0].offset
    data = cdn.get("data", archive, start, max(p.offset + p.size for p in places) - start)
    return [data[p.offset - start:p.offset - start + p.size] for p in places]


def batches(places: list[Place]) -> list[tuple[str | None, list[Place]]]:
    """What each request takes: a loose object, or a run of close neighbours in one archive."""
    out: list[tuple[str | None, list[Place]]] = []
    for p in sorted(places, key=lambda p: (p.archive or "", p.offset)):
        if p.archive and out and out[-1][0] == p.archive:
            run = out[-1][1]
            if (p.offset - (run[-1].offset + run[-1].size) <= MERGE_GAP
                    and p.offset + p.size - run[0].offset <= MERGE_MAX):
                run.append(p)
                continue
        out.append((p.archive, [p]))
    return out


@dataclass
class Tally:
    files: int = 0
    received: int = 0
    failed: list[str] = field(default_factory=list)
    locked: collections.Counter = field(default_factory=collections.Counter)  # key name -> files


def download(cdn: Cdn, places: dict[bytes, Place], files: list[File], out: Path, keys: TACTKeyStore, jobs: int) -> Tally:
    tally = Tally()
    targets = collections.defaultdict(list)
    for f in files:
        if f.key in places:
            targets[f.key].append(f)
        else:
            tally.failed.append(f"{f.path}: in no index")
    lock = threading.Lock()
    stop = threading.Event()

    def save(blob: bytes, place: Place, wants: list[File]) -> None:
        try:
            verify(blob, place.key)
            data = decompress_blte(blob, keys)
        except ValueError as e:
            m = NO_KEY.search(str(e))
            with lock:
                if m:
                    tally.locked[m[1]] += len(wants)
                else:
                    tally.failed += [f"{f.path}: {e}" for f in wants]
            return
        for f in wants:
            try:
                if len(data) != f.size:
                    raise ValueError(f"{len(data)} bytes, expected {f.size}")
                write_whole(out / f.path, data)
                with lock:
                    tally.files += 1
            except (OSError, ValueError) as e:
                with lock:
                    tally.failed.append(f"{f.path}: {e}")

    def work(archive: str | None, run: list[Place]) -> None:
        if stop.is_set():
            return
        try:
            blobs = fetch(cdn, archive, run)
        except RuntimeError as e:
            with lock:
                tally.failed += [f"{f.path}: {e}" for p in run for f in targets[p.key[:KEY]]]
            return
        with lock:
            tally.received += sum(map(len, blobs))
        for blob, place in zip(blobs, run):
            save(blob, place, targets[place.key[:KEY]])

    todo = batches([places[k] for k in targets])
    total = sum(places[k].size for k in targets)
    started = last = time.monotonic()
    pool = cf.ThreadPoolExecutor(jobs)
    try:
        for done in cf.as_completed([pool.submit(work, *t) for t in todo]):
            done.result()
            now = time.monotonic()
            if now - last >= 2:
                last = now
                rate = tally.received / (now - started)
                left = (total - tally.received) / rate if rate else 0
                say(f"  {human(tally.received)}/{human(total)}  {tally.files}/{len(files)} files  "
                    f"{human(rate)}/s  {left / 60:.0f} min left  failed={len(tally.failed)}")
    except BaseException:
        stop.set()
        raise
    finally:
        pool.shutdown(wait=True, cancel_futures=True)
    return tally


def load_keys(path: Path | None) -> TACTKeyStore:
    store = TACTKeyStore()
    for line in path.read_text(encoding="utf-8").splitlines() if path else ():
        parts = line.split("#")[0].split()
        if parts:
            name, key = bytes.fromhex(parts[0].lower().removeprefix("0x")), bytes.fromhex(parts[1])
            store.add_key(name, key)
            store.add_key(name[::-1], key)
    return store


def safe(path: str) -> bool:
    """Whether a path from the CDN stays inside the output folder."""
    return ":" not in path and not path.startswith("/") and ".." not in path.split("/")


# --- commands ---------------------------------------------------------------

def show_info(files: list[File]) -> None:
    groups: dict[str, list[File]] = collections.defaultdict(list)
    for f in files:
        parts = f.path.split("/")
        groups["/".join(parts[:2]) + "/" if len(parts) > 2 else parts[0] + "/" if len(parts) == 2 else "(root)"].append(f)
    print(f"{'files':>9}  {'download':>9}  {'on disk':>9}")
    for name, rows in [*sorted(groups.items()), ("total", files)]:
        packed = sum({f.key: f.packed for f in rows}.values())
        print(f"{len(rows):>9}  {human(packed):>9}  {human(sum(f.size for f in rows)):>9}  {name}")


def main() -> int:
    ap = argparse.ArgumentParser(description="Download Diablo IV's files from Blizzard's CDN.")
    ap.add_argument("command", choices=("info", "list", "get"))
    ap.add_argument("patterns", nargs="*", help='paths to take, such as "base/meta/*"')
    ap.add_argument("--name", action="append", default=[], help='asset names to take, such as "*barbarian*"')
    ap.add_argument("--all", action="store_true", help="get: take every file")
    ap.add_argument("--dry-run", action="store_true", help="get: only say how much it would download")
    ap.add_argument("--region", choices=("us", "eu", "kr"), default="us", help="whose build and CDN hosts to use (default: us)")
    ap.add_argument("--jobs", type=int, default=8, help="parallel requests (default: 8)")
    ap.add_argument("--keys", type=Path, help="text file of decryption keys")
    ap.add_argument("-o", "--out-dir", type=Path, help="where to write (default: .cache/<version>/files)")
    args = ap.parse_args()
    if args.jobs < 1:
        ap.error("--jobs must be at least 1")
    if args.command == "get" and not (args.patterns or args.name or args.all):
        ap.error("get needs a pattern, --name or --all")
    if args.all and (args.patterns or args.name):
        ap.error("--all takes everything: leave out the patterns and --name")
    keys = load_keys(args.keys)

    cdn = Cdn(args.region, args.jobs)
    say(f"Diablo IV {cdn.version} [{args.region}] {', '.join(cdn.hosts)}")
    build, config = cdn.config(cdn.build_key), cdn.config(cdn.cdn_key)
    files = load_files(cdn, build)

    if args.command == "info":
        show_info(files)
        return 0

    names: dict[int, str] = {}
    if args.name or args.command == "list":
        names = load_names(cdn, config, files, args.jobs)
    if args.patterns:
        match = re.compile("|".join(fnmatch.translate(p.replace("\\", "/")) for p in args.patterns), re.I).match
        files = [f for f in files if match(f.path)]
    if args.name:
        match = re.compile("|".join(map(fnmatch.translate, args.name)), re.I).match
        files = [f for f in files if match(sno_name(f.path, names))]

    if args.command == "list":
        for f in files:
            print(f"{f.size}\t{f.path}\t{sno_name(f.path, names)}")
        say(f"{len(files)} files, {human(sum(f.size for f in files))}")
        return 0

    if not files:
        say("nothing matches")
        return 1
    bad = [f.path for f in files if not safe(f.path)]
    if bad:
        raise RuntimeError(f"path leaves the output folder: {bad[0]}")

    out = args.out_dir or CACHE / cdn.version / "files"
    todo = []
    for f in files:
        try:
            have = (out / f.path).stat().st_size == f.size
        except OSError:
            have = False
        if not have:
            todo.append(f)
    need = sum(f.size for f in todo)
    say(f"{len(files)} files, {len(files) - len(todo)} already there; "
        f"to download {human(sum({f.key: f.packed for f in todo}.values()))}, {human(need)} on disk, into {out}")
    if args.dry_run or not todo:
        return 0
    out.mkdir(parents=True, exist_ok=True)
    free = shutil.disk_usage(out).free
    if need > free:
        raise RuntimeError(f"{human(need)} needed, {human(free)} free on the disk of {out}")

    places = locate(cdn, config, {f.key for f in todo}, args.jobs)
    tally = download(cdn, places, todo, out, keys, args.jobs)
    for line in tally.failed[:20]:
        say(f"FAIL {line}")
    if len(tally.failed) > 20:
        say(f"... and {len(tally.failed) - 20} more")
    for key, count in tally.locked.most_common():
        say(f"encrypted, no key {key}: {count} files left out")
    say(f"{tally.files} files written, {len(tally.failed)} failed, {sum(tally.locked.values())} encrypted")
    print(out)
    return 1 if tally.failed else 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except KeyboardInterrupt:
        sys.exit("stopped; run the same command again to go on")
    except (RuntimeError, OSError, ValueError, httpx.HTTPError) as e:
        sys.exit(f"error: {e}")
