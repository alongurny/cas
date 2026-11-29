//! `cas rehash` (spec/rehash.md): copy a store written before cas moved to
//! SHA-3, whose keys are `blake3:` keys, into a new store with `sha3-256:`
//! keys. Every blob reachable from the old store's variables is read in
//! its format, its keys are replaced by the new keys of the blobs they name
//! (children first), and it is printed again in that format, so the new
//! store holds the same histories, files and records under new keys.
//!
//! Nothing is hashed with blake3: the old store's bytes are trusted as they
//! are (run `cas fsck` with the old cas before). Keys of other algorithms
//! (`sha1:` git objects) stay as they are. Derived data (`derived/`
//! variables) is not copied: it is recomputed when asked for. Secrets kept
//! as blake3 keys (token hashes) are copied as they are and no longer match
//! any token, so tokens are made again; Argon2 password hashes likewise
//! verify nothing, and passwords are set again.

use crate::dir::{Blob, Dir, Item, tree_decode_uncut};
use crate::formats::{self, Format, Kind};
use crate::uni::Value;
use crate::{Error, Result, View};
use cas_core::algo::{self, Algorithm};
use cas_core::backend::Backend;
use cas_core::{Expect, Span, Store};
use std::cell::Cell;
use std::collections::{BTreeMap, HashMap};

thread_local! {
    static READING_OLD: Cell<bool> = const { Cell::new(false) };
}

/// Whether this thread is reading an old store, where `blake3` keys are
/// read (by length) in directory blobs.
pub(crate) fn reading_old() -> bool {
    READING_OLD.with(Cell::get)
}

const OLD: &str = "blake3:";

/// The format ids the last cas with blake3 keys wrote (and the ids of the
/// earlier versions it read), with their formats: a store need not hold
/// the format objects (a forge's does not).
/// The metaformat id of the last cas with blake3 keys.
const OLD_METAFORMAT: &str = "blake3:247aec05dec975e997766bd1487df528de393174aac58aa67591b09a059e1959";

const OLD_FORMATS: &[(&str, &str)] = &[
    ("blake3:3ab33f3f43b6d767f005d779b5eb6f3693bb1c8017046c9becde89bd0a4da721", "dir"),
    ("blake3:42553d24ad1ab31ae69cd119a8133790b8e9a61b0fc847aa9697c22e597bcfd1", "tree"),
    ("blake3:180c8de4636b6fa76c8e383dd0c8f17fae95a84265ebc5041b6a83359205414f", "raw"),
    ("blake3:74b465cb03dc642ada69299cec84263aeaa705ece92f06f10e939a38063dd2f2", "exec"),
    ("blake3:37c79043a2c82724779c90d4221e872a9f31636d275bde45e39b016999ce1f71", "symlink"),
    ("blake3:7bc669a4a05f32effbaa81a405fbaf56d6c1ed73cb7989fa7d2401031cb92d1a", "git-blob"),
    ("blake3:1a519f1a7f1db77e80fd387a449447ca7e0af18f2ac778bdf195d8712c24230f", "git-tree"),
    ("blake3:343f83d3763313f2f51887db40c4f71a148245ab4aac341d4fad6553645019bc", "git-commit"),
    ("blake3:00146aee1934d3782547925a1a1f22c953601e2ddc68f754668f23a53f50676b", "git-tag"),
    ("blake3:f164cdacf5cd94bc0f666b0fd4df8eabf78ada0820b46a03275d3ff46b7ae2b6", "git-commits"),
    ("blake3:ae19c051c580704dc4861d5b2409c5048416802637f7f5f6206beeb796b01261", "git-tags"),
    ("blake3:224fb9461a59bda8c141bfbe6cd53604380e95d76b031ab3611c6a8b5469f401", "uni-bin"),
    ("blake3:41771f0828b91635e4ef0cc55c97433211fd9fb41aaabfa36169653a0ea01402", "uni-txt"),
    ("blake3:9a6145b433383200833642a6c2451ccddbb91f2ef4cdca155b21bab73d967499", "annotated"),
    ("blake3:5c787ca62c42ef48df2a82160ba61b647d741212f4d42f0903494b732e97d06e", "annotated"),
    ("blake3:837dd8145caf0168761765bea0bd2731953be21cc7c5694f7766647f12070daa", "diff"),
    ("blake3:88980e3b40113832a81eef17498d518c0125fd6a86d5c4aeacd8f81a38213054", "directory"),
    ("blake3:b489a153d709682dd454b4a056f8c24682cc5258306d562cab191c0a9b85f727", "directory"),
    ("blake3:65ceb8ecfbb884f87172410c1fa7a7f48791888add112db60ed53b5f2936847b", "commit"),
    ("blake3:c39c51939829988f409f98f61c2eae17e1527a0f99c2e3a7bcc0f20c15fa19a3", "annotation"),
    ("blake3:24424ab5766e3dd9cd5ced786939b84f370658c3875b246991618b7cc7aa5a05", "lines"),
    ("blake3:e6a3566191f36f8f1d363dba0dcdfda3b5cc3ec480260eaec7a4d8acc7a9b3c9", "runs"),
    ("blake3:e650936864c0eae6771b3944150f61d2233a26de8398e4f38149671cf1b8bc06", "release"),
    ("blake3:9e79b6ba3e0de1756d11f4d514ca413663b5c90fbc0ea2e33ce147fed33c88c2", "release"),
    ("blake3:16c2e2fa23e79f7538123c03846d6f563a16a40f6f66439b84b28504b3b4880b", "note"),
    ("blake3:afdf1763d47f0b6788726769c16cacc63ec0f31d345ff740f3e25c77ab4f39dc", "prose"),
    ("blake3:fea1aecd52223b85ed0c6869e9c027f3bbd7569693b1d9ddb0cdb0f2eba9488f", "author"),
    ("blake3:61965bc3151d359e5329948088cc920af370a42c2df88a32be0752875844cf45", "tag"),
    ("blake3:9f2583f49114df05feab6d4727d39f5f2e1d0617571f541038d7a3fa3c1a7b7a", "manifest"),
    ("blake3:fc4384fc793322fe72246b20ab525dda0a8f64b84521012ee1f872d919fa090c", "manifest"),
    ("blake3:41c844634bcbfd2562232a80d7702e1761c68b778c5002ad3237221ce6d90606", "manifest"),
    ("blake3:07b3b87540fb330a9c539c1ede4a3265d10caac9db28ecb5c2a2265b1618047b", "lean-decl"),
    ("blake3:651c241e01cc3cd95de1e0ddd3138ca66e662559a0db6180f9c14c5e28ca6088", "lean-env"),
    ("blake3:e0b40a51a230e7a561e03cae3dcbe6393cdb8b86703b2f1564faa679ef01b572", "lean-proof"),
];

/// What a rehash did.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Report {
    /// Blobs written to the new store.
    pub blobs: usize,
    /// Variables written to the new store.
    pub variables: usize,
    /// Variables left out: derived data.
    pub derived: usize,
    /// Blobs of formats this cas does not know, copied byte for byte.
    pub opaque: usize,
}

struct Rehash<'a> {
    old: &'a dyn Backend,
    new: &'a dyn Store,
    alg: &'static Algorithm,
    /// Old key to new key.
    memo: HashMap<String, String>,
    /// Old format id to the format it names.
    formats: HashMap<String, Option<&'static Format>>,
    report: Report,
}

fn err(what: impl Into<String>) -> Error {
    Error::Store(cas_core::Error::Unavailable(what.into()))
}

/// Rehash every variable of `old` (and all it reaches) into `new`.
pub fn rehash(old: &dyn Backend, new: &dyn Store) -> Result<Report> {
    // Histories are long chains of commits: walk them on a deep stack.
    std::thread::scope(|s| {
        std::thread::Builder::new()
            .stack_size(1 << 30)
            .spawn_scoped(s, || {
                READING_OLD.with(|r| r.set(true));
                let mut r = Rehash {
                    old,
                    new,
                    alg: algo::default(),
                    memo: HashMap::new(),
                    formats: HashMap::new(),
                    report: Report::default(),
                };
                r.all()?;
                Ok(r.report)
            })
            .expect("a thread")
            .join()
            .unwrap_or_else(|p| std::panic::resume_unwind(p))
    })
}

impl Rehash<'_> {
    fn all(&mut self) -> Result<()> {
        // A store that described its formats (by the metaformat) still does.
        if self.old.has(OLD_METAFORMAT)? {
            formats::publish(self.new)?;
        }
        for name in self.variables()? {
            if name.starts_with("derived/") {
                self.report.derived += 1;
                continue;
            }
            let Some(value) = self.old.get(&name)? else { continue };
            let new_name = self.text(&name)?;
            let new_value = match std::str::from_utf8(&value) {
                Ok(t) => self.text(t)?.into_bytes(),
                Err(_) => value,
            };
            self.new.write(&new_name, &new_value, &Expect::Absent)?;
            self.report.variables += 1;
        }
        Ok(())
    }

    /// Every variable of the old store.
    fn variables(&self) -> Result<Vec<String>> {
        let mut out = Vec::new();
        let mut from: Option<Vec<u8>> = None;
        loop {
            let page = self.old.list(&Span { from: from.clone(), to: None }, 4096)?;
            let Some(last) = page.last() else { break };
            let mut next = last.as_bytes().to_vec();
            next.push(0);
            from = Some(next);
            out.extend(
                page.into_iter().filter(|k| matches!(cas_core::key::classify(k), Some(cas_core::key::Parsed::Var))),
            );
        }
        Ok(out)
    }

    /// The format an old format id names, read from the format object the
    /// old store holds (`name <alias>` on its first line).
    fn format(&mut self, id: &str) -> Result<Option<&'static Format>> {
        if let Some(f) = self.formats.get(id) {
            return Ok(*f);
        }
        let known = OLD_FORMATS.iter().find(|(i, _)| *i == id).and_then(|(_, a)| formats::by_alias(a));
        let f = if known.is_some() {
            known
        } else if id.starts_with(OLD) {
            match self.old.get(id)? {
                Some(b) => std::str::from_utf8(&b)
                    .ok()
                    .and_then(|t| t.lines().next()?.strip_prefix("name ").map(str::to_string))
                    .and_then(|alias| formats::by_alias(&alias)),
                None => None,
            }
        } else {
            formats::by_id(id)
        };
        self.formats.insert(id.to_string(), f);
        Ok(f)
    }

    /// The new view for the old `<format> <key>`.
    fn view(&mut self, format: &str, key: &str) -> Result<(String, String)> {
        let f = self.format(format)?;
        let new_format = match f {
            Some(f) => f.id().to_string(),
            None => self.blob(None, format)?,
        };
        Ok((new_format, self.blob(f, key)?))
    }

    /// The new key of the old blob `key`, read as `format`, writing it
    /// (and all it holds) to the new store.
    fn blob(&mut self, format: Option<&'static Format>, key: &str) -> Result<String> {
        if let Some(k) = self.memo.get(key) {
            return Ok(k.clone());
        }
        let bytes = self.old.get(key)?.ok_or_else(|| err(format!("the old store lacks {key}")))?;
        let new_bytes = self.rewrite(format, key, &bytes)?;
        let new_key = if key.starts_with(OLD) {
            self.alg.key(&new_bytes)
        } else if new_bytes == bytes {
            key.to_string()
        } else {
            return Err(err(format!("{key} holds blake3 keys but is not a blake3 blob")));
        };
        if !self.new.has_many(std::slice::from_ref(&new_key))?[0] {
            self.new.write(&new_key, &new_bytes, &Expect::Absent)?;
            self.report.blobs += 1;
        }
        self.memo.insert(key.to_string(), new_key.clone());
        Ok(new_key)
    }

    /// A key found without a format (in text or a `uni` string): the blob
    /// as already rehashed, or copied as bytes; a string that names no
    /// blob of the old store (a token's hash) stays as it is.
    fn bare(&mut self, key: &str) -> Result<String> {
        if let Some(k) = self.memo.get(key) {
            return Ok(k.clone());
        }
        if !self.old.has(key)? {
            return Ok(key.to_string());
        }
        self.blob(None, key)
    }

    /// `text` with each old view (`<key> <key>`) and each other old key
    /// replaced by its new one.
    fn text(&mut self, text: &str) -> Result<String> {
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(at) = rest.find(OLD) {
            let (before, from) = rest.split_at(at);
            out.push_str(before);
            let Some(k) = old_key_at(from) else {
                out.push_str(OLD);
                rest = &from[OLD.len()..];
                continue;
            };
            let after = &from[k.len()..];
            if let Some(k2) = after.strip_prefix(' ').and_then(old_key_at) {
                let (f, key) = self.view(k, k2)?;
                out.push_str(&f);
                out.push(' ');
                out.push_str(&key);
                rest = &after[1 + k2.len()..];
            } else {
                out.push_str(&self.bare(k)?);
                rest = after;
            }
        }
        out.push_str(rest);
        Ok(out)
    }

    /// The bytes of an old blob of `format` with its keys replaced. The
    /// blob is parsed and printed in its format; formats that hold no keys
    /// are copied as they are.
    fn rewrite(&mut self, format: Option<&'static Format>, key: &str, b: &[u8]) -> Result<Vec<u8>> {
        let Some(f) = format else {
            if key.starts_with(OLD) {
                self.report.opaque += 1;
            }
            return Ok(b.to_vec());
        };
        let bad = |e: String| crate::malformed(key, e);
        Ok(match (&f.kind, f.alias) {
            (Kind::Dir(Dir::Text), _) => self.text_dir(key, b)?,
            (Kind::Dir(Dir::Tree), _) => self.tree(key, b)?,
            (_, a) if crate::typed::by_type(a).is_some() => {
                self.typed(crate::typed::by_type(a).unwrap(), b).map_err(bad)?
            }
            (_, "uni-bin" | "git-tags" | "lean-env") => {
                let v = Value::deserialize(b).map_err(bad)?;
                self.uni(&v)?.serialize()
            }
            (_, "uni-txt") => {
                let v = Value::from_text(std::str::from_utf8(b).map_err(|_| bad("not UTF-8".into()))?).map_err(bad)?;
                self.uni(&v)?.to_text().into_bytes()
            }
            (_, "git-commits") => {
                let v = Value::deserialize(b).map_err(bad)?;
                let commit = formats::by_alias("commit");
                let mut m = BTreeMap::new();
                for (k, c) in v.as_map().ok_or_else(|| bad("not a map".into()))? {
                    let k = k.as_str().ok_or_else(|| bad("a key is not a string".into()))?;
                    m.insert(Value::str(self.blob(commit, k)?), c.clone());
                }
                Value::Map(m).serialize()
            }
            (_, "annotated" | "diff") => self.headers(f.alias, key, b)?,
            (_, "lean-proof") => {
                let mut r: cas_lean::unit::Record = cas_lean::unit::decode(b).map_err(bad)?;
                let decl = formats::by_alias("lean-decl");
                for (_, k) in r.against.iter_mut() {
                    *k = self.blob(decl, k)?;
                }
                cas_lean::unit::encode(&r)
            }
            _ => b.to_vec(),
        })
    }

    fn uni(&mut self, v: &Value) -> Result<Value> {
        Ok(match v {
            Value::Str(s) => Value::Str(self.text(s)?),
            Value::Map(m) => {
                let mut out = BTreeMap::new();
                for (k, v) in m {
                    out.insert(self.uni(k)?, self.uni(v)?);
                }
                Value::Map(out)
            }
        })
    }

    /// An `annotated` or `diff` blob: views only on its header lines (a
    /// diff's other lines are file contents and stay as they are).
    fn headers(&mut self, alias: &str, key: &str, b: &[u8]) -> Result<Vec<u8>> {
        let text = std::str::from_utf8(b).map_err(|_| crate::malformed(key, "not UTF-8"))?;
        let mut out = String::with_capacity(text.len());
        let mut hunk = false;
        for (i, line) in text.split_inclusive('\n').enumerate() {
            let header = match alias {
                "annotated" => i == 0,
                _ => {
                    if line.starts_with("path ") {
                        hunk = false;
                    } else if line.starts_with("@@ ") {
                        hunk = true;
                    }
                    !hunk && (i == 0 || line.starts_with("old ") || line.starts_with("new "))
                }
            };
            if header { out.push_str(&self.text(line)?) } else { out.push_str(line) }
        }
        Ok(out.into_bytes())
    }

    /// A `dir` blob: lines `<format> <key> <name>`, in name order.
    fn text_dir(&mut self, key: &str, b: &[u8]) -> Result<Vec<u8>> {
        let text = std::str::from_utf8(b).map_err(|_| crate::malformed(key, "not UTF-8"))?;
        let mut items = Vec::new();
        for line in text.lines() {
            let mut parts = line.splitn(3, ' ');
            let (Some(f), Some(k), Some(name)) = (parts.next(), parts.next(), parts.next()) else {
                return Err(crate::malformed(key, format!("bad line {line:?}")));
            };
            let (f, k) = self.view(f, k)?;
            items.push(Item { name: name.to_string(), child: View { format: f, key: k } });
        }
        Ok(Dir::text_encode(&items))
    }

    /// A `tree` directory: its entries, read from all its old blobs, are
    /// cut again (the cuts follow the hash of each name) and written; the
    /// bytes of the new top blob.
    fn tree(&mut self, key: &str, b: &[u8]) -> Result<Vec<u8>> {
        let mut old_items = Vec::new();
        self.tree_items(key, b, &mut old_items)?;
        let mut items = Vec::with_capacity(old_items.len());
        for i in old_items {
            let (f, k) = self.view(&i.child.format, &i.child.key)?;
            items.push(Item { name: i.name, child: View { format: f, key: k } });
        }
        let (top, blobs) = Dir::Tree.blobs(self.alg, &items);
        let mut top_bytes = Vec::new();
        for (k, v) in blobs {
            if k == top {
                top_bytes = v;
            } else if !self.new.has_many(std::slice::from_ref(&k))?[0] {
                self.new.write(&k, &v, &Expect::Absent)?;
                self.report.blobs += 1;
            }
        }
        Ok(top_bytes)
    }

    fn tree_items(&mut self, key: &str, b: &[u8], out: &mut Vec<Item>) -> Result<()> {
        match tree_decode_uncut(b).map_err(|e| crate::malformed(key, e))? {
            Blob::Items(items) => out.extend(items),
            Blob::Parts { parts, .. } => {
                for (_, k) in parts {
                    let bytes = self.old.get(&k)?.ok_or_else(|| err(format!("the old store lacks {k}")))?;
                    self.tree_items(&k, &bytes, out)?;
                }
            }
        }
        Ok(())
    }

    /// A blob of a format given as a type: each key (32 bytes, a blake3
    /// key in an old store) replaced, the list put in order again.
    fn typed(&mut self, t: &'static crate::typed::Type, b: &[u8]) -> std::result::Result<Vec<u8>, String> {
        let mut v = t.parse(b)?;
        let mut map = |r: &crate::typed::Rec, rv: &mut crate::typed::RecV| -> std::result::Result<(), String> {
            let mut tags = rv.kinds.clone().into_iter();
            for (i, kf) in r.keys.iter().enumerate() {
                let target = if kf.targets.len() > 1 {
                    kf.targets[usize::from(tags.next().ok_or("a tag is missing")?) - 1]
                } else {
                    kf.targets[0]
                };
                if rv.keys[i] == crate::typed::NONE {
                    continue;
                }
                let old = format!("{OLD}{}", hex(&rv.keys[i]));
                let new = self.blob(formats::by_alias(target), &old).map_err(|e| e.to_string())?;
                rv.keys[i] = crate::typed::key_bytes(&new).ok_or("a new key is not a sha3-256 key")?;
            }
            Ok(())
        };
        if let (Some(h), Some(hv)) = (&t.head, &mut v.head) {
            map(h, hv)?;
        }
        if let Some((r, order)) = &t.list {
            for e in &mut v.list {
                map(r, e)?;
            }
            if *order == crate::typed::Order::Sorted && !r.name {
                v.list.sort_by(|a, b| a.keys[0].cmp(&b.keys[0]));
            }
        }
        let out = t.print(&v);
        t.check(&out)?;
        Ok(out)
    }
}

/// The old key at the start of `s`: `blake3:` and 64 lowercase hex digits.
fn old_key_at(s: &str) -> Option<&str> {
    let k = s.get(..OLD.len() + 64)?;
    let hex = &k[OLD.len()..];
    (k.starts_with(OLD) && hex.bytes().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f'))).then_some(k)
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}
