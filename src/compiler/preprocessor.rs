use crate::compiler::{DependencyResolver, resolver};



pub type PreprocessorInput = String;

#[derive(thiserror::Error, Debug)]
pub enum PreprocessorError {

}

pub struct Preprocessor<Resolver: DependencyResolver> {
    include_symbol: &'static str,
    resolver: Resolver,
}

impl<Resolver: DependencyResolver> Preprocessor<Resolver> {
    fn new (
        resolver: Resolver,
    ) -> Self {
        Self { 
            resolver
        }
    }

    fn check_for_inlucde_symbol(&mut self, row: &mut str) -> bool {
        if row.starts_with(self.include_symbol) {
            return true;
        }
        false
    }

    fn unwrap_includes(&mut self, source: String) -> Result<String, PreprocessorError> {
        let mut unwrapped_string = String::new();
        Ok("".to_string())
    }
}

