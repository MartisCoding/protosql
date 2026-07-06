mod representation;
mod preprocessor;
mod resolver;

pub trait CompilationStage {
    type Input;
    type Output; 
    type Error;

    fn sequence_number(&self) -> u8;
    
    fn execute(&mut self, input: Self::Input) -> Result<Self::Output, Self::Error>;
}

pub struct MergePlan {
    pub names: Vec<String>,
    pub sources: Vec<String>,
}

