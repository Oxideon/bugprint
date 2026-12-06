#[derive(Debug, Clone)]
pub struct CliArgs {
    pub command: Option<String>,
    pub positional: Vec<String>,
    pub options: Vec<CliOption>,
}

#[derive(Debug, Clone)]
pub struct CliOption {
    pub name: String,
    pub value: Option<String>,
    pub is_short: bool,
}
