# Rehash: stores from before SHA-3

cas hashes with SHA-3 alone: blob keys are `sha3-256:` and 64 lowercase hex digits. Stores written
before kept `blake3:` keys, and cas no longer computes blake3. `cas rehash <old store>` copies such a
store into the store `--store` names (a new one), with new keys.

## What is copied

Every variable of the old store, and every blob it reaches, children before parents. A blob is read
in its format, each key in it is replaced by the new key of the blob it names, and it is printed
again in that format, so the new blob is valid in it (`cas fsck` checks). The new key is the
`sha3-256` key of the new bytes. In each format:

- formats given as types ([types.md](types.md): `directory`, `commit`, `release`, ...): each 32-byte
  key is the old blob's blake3 digest; it becomes the new blob's SHA3-256 digest, and a list sorted
  by its first key is sorted again;
- `dir`: each line's view;
- `tree`: all entries of the directory, read from all its old blobs, are cut again, since the cuts
  follow the hash of each name ([formats/tree.md](formats/tree.md));
- `uni-bin`, `uni-txt`, `git-tags`, `lean-env`: each string, with each view or key in it;
  `git-commits`: each commit's key;
- `annotated` and `diff`: the views on their header lines (a diff's other lines are file contents);
- `lean-proof`: the keys of the declarations it was made against;
- every other format holds no keys and is copied as it is.

A format is known by its id: the ids the last blake3 cas wrote (and the earlier versions it read)
are listed in the tool, and a store that holds a format object names its format on the object's
first line. A view whose format is still unknown is copied byte for byte, and counted. A blob under
a key of another algorithm (`sha1:` git objects) keeps its key. A variable's name and value keep
their text with each view and key replaced. Format objects are written to the new store when the
old one held the metaformat.

## What is not

- Derived data (`derived/` variables) is recomputed when asked for.
- Unreachable blobs.
- Secrets kept as blake3 keys of themselves, which no longer match: access tokens are made again
  (`cas access`, `cas-forge token`), and so are forge passwords, kept as Argon2 hashes before
  (`cas-forge password`); passwords are now Balloon hashes over SHA3-256
  ([forge/account.md](forge/account.md)).

Nothing is hashed with blake3, so the old store's bytes are trusted: check it with `cas fsck` of the
last blake3 cas first.
