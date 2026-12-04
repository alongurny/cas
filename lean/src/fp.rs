//! Row ids (spec/lean/derivation.md, "Ids"): a row's id is the SHA3-256
//! hash of its fields, the first being its kind, where a child enters as
//! its own id. Ids are hash-consed: two rows have the same id exactly when
//! their kinds and fields are the same and their children have the same
//! ids, so (but for a SHA3-256 collision) exactly when they are the same
//! term, level or list.
//!
//! An earlier id, the polynomial with the fields as coefficients at a
//! random point, was not injective on nested rows: with children entering
//! as their own ids, `h u v` and `v u h` got the same id at every point.

/// A row's id: the 32 bytes of its hash, as four little-endian words.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Id(pub [u64; 4]);

/// What ids are made under. Ids no longer depend on a random point; the
/// handle stays so that a checker names one place where they are made.
#[derive(Clone, Copy, Debug)]
pub struct Point(());

impl Point {
    /// The ids of a derivation (the commitment is no longer needed: a hash
    /// id is the same for every draw).
    pub fn from_commitment(_commitment: &[u8; 32]) -> Point {
        Point(())
    }

    /// The id of a row with these fields, the first being its kind: the
    /// SHA3-256 hash, under the context `cas-lean row id v1`, of the field
    /// count (u64) and each field, a number as the byte 0 and its eight
    /// little-endian bytes, a child as the byte 1 and its 32-byte id.
    pub fn id(&self, fields: &[Field]) -> Id {
        let mut h = crate::hash::Hasher::new_derive_key("cas-lean row id v1");
        h.update(&(fields.len() as u64).to_le_bytes());
        for f in fields {
            match f {
                Field::Num(n) => {
                    h.update(&[0]).update(&n.to_le_bytes());
                }
                Field::Id(id) => {
                    h.update(&[1]);
                    for w in id.0 {
                        h.update(&w.to_le_bytes());
                    }
                }
            }
        }
        let d = h.finalize();
        let w = |i: usize| u64::from_le_bytes(d[8 * i..8 * i + 8].try_into().unwrap());
        Id([w(0), w(1), w(2), w(3)])
    }
}

/// One field: a number, or a child's id.
#[derive(Clone, Copy, Debug)]
pub enum Field {
    Num(u64),
    Id(Id),
}

/// Bytes as fields: their count, then 32-bit limbs.
pub fn limbs(bytes: &[u8], out: &mut Vec<Field>) {
    out.push(Field::Num(bytes.len() as u64));
    for c in bytes.chunks(4) {
        let mut w = [0u8; 4];
        w[..c.len()].copy_from_slice(c);
        out.push(Field::Num(u32::from_le_bytes(w) as u64));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The collision of the polynomial id: `(h u) v` against `(v u) h`.
    #[test]
    fn nested_applications_differ() {
        let p = Point::from_commitment(&[7; 32]);
        let leaf = |n: u64| p.id(&[Field::Num(1), Field::Num(n)]);
        let (h, u, v) = (leaf(1), leaf(2), leaf(3));
        let app = |f: Id, a: Id| p.id(&[Field::Num(4), Field::Id(f), Field::Id(a)]);
        assert_ne!(app(app(h, u), v), app(app(v, u), h));
        assert_eq!(app(app(h, u), v), app(app(h, u), v));
    }

    /// A number and a child never encode alike.
    #[test]
    fn numbers_and_children_differ() {
        let p = Point::from_commitment(&[0; 32]);
        let c = p.id(&[Field::Num(0)]);
        assert_ne!(p.id(&[Field::Num(4), Field::Id(c)]), p.id(&[Field::Num(4), Field::Num(c.0[0])]));
    }
}
