// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

#[macro_use]
mod macros;
mod ast_type;
mod expression;
mod position;
mod program;
mod statement;
mod structs;

use crate::jni_utils::JniUtils;
use jni::{objects::JObject, JNIEnv};
use viper_sys::wrappers::viper::silver::ast;

pub use self::{expression::*, structs::*};

#[derive(Clone, Copy)]
pub struct AstFactory<'a> {
    env: &'a JNIEnv<'a>,
    jni: JniUtils<'a>,
}

impl<'a> AstFactory<'a> {
    pub fn new(env: &'a JNIEnv) -> Self {
        let jni = JniUtils::new(env);
        AstFactory { env, jni }
    }

    // === Info ===

    fn no_info(&self) -> JObject<'_> {
        self.jni
            .unwrap_result(ast::NoInfo_object::with(self.env).singleton())
    }

    fn simple_info(&self, comments: &[&str]) -> JObject<'_> {
        self.jni.unwrap_result(
            ast::SimpleInfo::with(self.env).new(
                self.jni.new_seq(
                    &comments
                        .iter()
                        .map(|x| self.jni.new_string(x))
                        .collect::<Vec<JObject>>(),
                ),
            ),
        )
    }

    /// Creates a new `AnnotationInfo` object with the specified key and associated values.
    fn annotation_info(&self, key: &str, values: &[&str]) -> JObject<'_> {
        let values: Vec<JObject> = values.iter().map(|v| self.jni.new_string(*v)).collect();
        let map = self
            .jni
            .new_map(&[(self.jni.new_string(key), self.jni.new_seq(&values))]);
        self.jni
            .unwrap_result(ast::AnnotationInfo::with(self.env).new(map))
    }

    fn info(&self, annotations: &[(&str, &str)]) -> JObject<'_> {
        if annotations.is_empty() {
            return self.no_info();
        }
        let entries: Vec<(JObject, JObject)> = annotations
            .iter()
            .map(|&(k, v)| {
                (
                    self.jni.new_string(k),
                    self.jni.new_seq(&[self.jni.new_string(v)]),
                )
            })
            .collect();
        self.jni
            .unwrap_result(ast::AnnotationInfo::with(self.env).new(self.jni.new_map(&entries)))
    }

    fn no_trafos(&self) -> JObject<'_> {
        self.jni
            .unwrap_result(ast::NoTrafos_object::with(self.env).singleton())
    }
}
