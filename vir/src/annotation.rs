//! Helpers for attaching Viper annotations (`AnnotationInfo`) to VIR nodes.
//! VIR nodes are immutable arena data, so tagging one allocates a copy.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::{
    with_vcx, FunctionGen, FunctionGenData, MethodGen, MethodGenData, StmtGen, StmtGenData, VirCtxt,
};

/// Viper `AnnotationInfo`: e.g. ("gpu_barrier", ["b0", "requires"]).
/// A newtype (not an alias) so that this crate can implement serde for it.
#[derive(Clone, Copy, Debug, Default, Hash, PartialEq, Eq)]
pub struct Annotations<'vir>(pub &'vir [(&'vir str, &'vir [&'vir str])]);

impl Serialize for Annotations<'_> {
    fn serialize<S: Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(ser)
    }
}

impl<'vir> Deserialize<'vir> for Annotations<'vir> {
    fn deserialize<D: Deserializer<'vir>>(deser: D) -> Result<Self, D::Error> {
        let entries = Vec::<(String, Vec<String>)>::deserialize(deser)?;
        Ok(with_vcx(|vcx| {
            let entries: Vec<_> = entries
                .iter()
                .map(|(key, values)| {
                    let values: Vec<_> = values.iter().map(|v| vcx.alloc_str(v)).collect();
                    (vcx.alloc_str(key), vcx.alloc_slice(&values))
                })
                .collect();
            Annotations(vcx.alloc_slice(&entries))
        }))
    }
}

impl<'tcx> VirCtxt<'tcx> {
    /// One annotation `@key(values..)`, copied into the arena.
    pub fn mk_annotation<'vir>(&'vir self, key: &str, values: &[&str]) -> Annotations<'vir> {
        let values: Vec<&'vir str> = values.iter().map(|v| self.alloc_str(v)).collect();
        Annotations(self.alloc_slice(&[(self.alloc_str(key), self.alloc_slice(&values))]))
    }
}

impl<'vir, Curr, Next> MethodGenData<'vir, Curr, Next> {
    pub fn annotated(&'vir self, annotations: Annotations<'vir>) -> MethodGen<'vir, Curr, Next> {
        with_vcx(|vcx| {
            vcx.alloc(Self {
                annotations,
                ..*self
            })
        })
    }
}

impl<'vir, Curr, Next> FunctionGenData<'vir, Curr, Next> {
    pub fn annotated(&'vir self, annotations: Annotations<'vir>) -> FunctionGen<'vir, Curr, Next> {
        with_vcx(|vcx| {
            vcx.alloc(Self {
                annotations,
                ..*self
            })
        })
    }
}

impl<'vir, Curr, Next> StmtGenData<'vir, Curr, Next> {
    pub fn annotated(&'vir self, annotations: Annotations<'vir>) -> StmtGen<'vir, Curr, Next> {
        with_vcx(|vcx| {
            vcx.alloc(Self {
                annotations,
                ..*self
            })
        })
    }
}
