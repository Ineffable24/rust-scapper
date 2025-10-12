pub trait GameWrapper {

    type Wrapper;
    
    fn new(size: usize, fail_on_invalid_step: bool) -> Result<Self::Wrapper, String>;
    
    fn launch(self);
}